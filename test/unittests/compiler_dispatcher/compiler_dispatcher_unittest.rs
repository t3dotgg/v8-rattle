// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc

use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, IdleTask, IdleTask_vtable, JobHandle, JobHandle_vtable, JobTask,
    PageAllocator, Platform, Platform_vtable, TaskPriority, TaskRunner, ThreadIsolatedAllocator, TracingController,
};
use crate::include::v8_primitive::String__ExternalOneByteStringResource;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_0c88_ba6eb99c4bf50c88, __Cr_unique_ptr_4501_64501,
    __Cr_unique_ptr_JobTask_1a2db, __Cr_unique_ptr_Task_abff1, make_unique_T_712, op_eq, unique_ptr_0f9d,
    unique_ptr_10c9, unique_ptr_2466, unique_ptr_2d0a, unique_ptr_53af, unique_ptr_792f, unique_ptr_8ab6,
    unique_ptr_985c, unique_ptr_IdleTask, unique_ptr_JobHandle, unique_ptr_ScopedBlockingCall,
    unique_ptr_ScopedBoostablePriority, unique_ptr_a7ef, unique_ptr_bcc6, unique_ptr_d5a6, unique_ptr_e734,
    unique_ptr_ffdd,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_Job_ptr;
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::atomic_utils::AtomicValue;
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeConstants;
use crate::src::common::globals::JSParameterCount;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::{LazyCompileDispatcher, lazy_compile_dispatcher_job_state};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagList, FlagValue, v8_flags};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::init::v8::V8;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::test_::unittests::copies::lib::__memory::shared_ptr::make_shared_1d71;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::make_unique_DeferredJobHandle_0;
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_947eb, __Cr_source_location___impl_value_cbc08,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperNE_atomic_State_State, CmpHelperNE_bool_bool,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_LazyCompileDispatcherTest;
use crate::test_::unittests::test_helpers::{CreateSharedFunctionInfo, ScriptResource, SourceCharacterStreamForShared};
use crate::test_::unittests::test_utils::{
    TestWithNativeContext, WithDefaultPlatformMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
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
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestFlags {
    pub _empty: u8,
}

impl LazyCompileDispatcherTestFlags {
    #[inline]
    pub unsafe fn SetFlagsForTest() {
        rt::check!((*LazyCompileDispatcherTestFlags_save_flags_.p()).is_null(), V8_Fatal, c"(save_flags_) == nullptr");
        let p_1 = rt::operator_new(size_of::<SaveFlags>()) as *mut SaveFlags;
        SaveFlags::ctor(p_1);
        *LazyCompileDispatcherTestFlags_save_flags_.p() = p_1;
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).lazy_compile_dispatcher, true);
        FlagList::EnforceFlagImplications();
    }

    #[inline]
    pub unsafe fn RestoreFlags() {
        rt::check!(!(*LazyCompileDispatcherTestFlags_save_flags_.p()).is_null(), V8_Fatal, c"(save_flags_) != nullptr");
        let p_1 = *LazyCompileDispatcherTestFlags_save_flags_.p();
        if !p_1.is_null() {
            SaveFlags::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
        *LazyCompileDispatcherTestFlags_save_flags_.p() = std::ptr::null_mut::<SaveFlags>();
    }
}

pub static LazyCompileDispatcherTestFlags_save_flags_: rt::Global<*mut SaveFlags> =
    rt::Global::new(std::ptr::null_mut::<SaveFlags>());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest {
    pub base: TestWithNativeContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest_vtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTest),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTest),
    pub SetUp: unsafe fn(*mut LazyCompileDispatcherTest),
    pub TearDown: unsafe fn(*mut LazyCompileDispatcherTest),
    pub TestBody: unsafe fn(*mut LazyCompileDispatcherTest),
    pub Setup: unsafe fn(*mut LazyCompileDispatcherTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LazyCompileDispatcherTest_VTABLE: rt::Const<(rt::VTable<LazyCompileDispatcherTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LazyCompileDispatcherTest_vtable {
            destroy: LazyCompileDispatcherTest::dtor,
            delete: |p0| unsafe {
                LazyCompileDispatcherTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LazyCompileDispatcherTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContext::internal_ctor_9bc85(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) = &raw const LazyCompileDispatcherTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContext::internal_dtor_fe459(this as *mut TestWithNativeContext);
    }

    #[inline]
    pub unsafe fn SetUpTestSuite() { LazyCompileDispatcherTestFlags::SetFlagsForTest(); }

    #[inline]
    pub unsafe fn TearDownTestSuite() { LazyCompileDispatcherTestFlags::RestoreFlags(); }

    #[inline]
    pub unsafe fn EnqueueUnoptimizedCompileJob(
        dispatcher: *mut LazyCompileDispatcher,
        isolate: *mut Isolate,
        shared: Handle<SharedFunctionInfo>,
    ) {
        if LazyCompileDispatcher::IsEnqueued(
            dispatcher,
            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
        ) {
            return;
        }
        LazyCompileDispatcher::Enqueue(
            dispatcher,
            Isolate::main_thread_local_isolate(isolate),
            shared,
            SourceCharacterStreamForShared(
                isolate,
                DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredPostJob {
    pub job_task_: __Cr_unique_ptr_JobTask_1a2db,
    pub priority_: TaskPriority,
    /// Non-owning pointer to the handle returned by PostJob. The handle holds
    /// a pointer to this instance, and registers/deregisters itself on
    /// constuction/destruction.
    pub deferred_handle_: *mut DeferredPostJob_DeferredJobHandle,
    pub real_handle_: unique_ptr_JobHandle,
    pub was_cancelled_: bool,
    pub do_post_: bool,
}

impl DeferredPostJob {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            job_task_: __Cr_unique_ptr_JobTask_1a2db::new_157(),
            priority_: 0,
            deferred_handle_: std::ptr::null_mut::<DeferredPostJob_DeferredJobHandle>(),
            real_handle_: unique_ptr_JobHandle::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            was_cancelled_: false,
            do_post_: false,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredPostJob_DeferredJobHandle {
    pub base: JobHandle,
    pub owner_: *mut DeferredPostJob,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredPostJob_DeferredJobHandle_vtable {
    pub destroy: unsafe fn(*mut DeferredPostJob_DeferredJobHandle),
    pub delete: unsafe fn(*mut DeferredPostJob_DeferredJobHandle),
    pub NotifyConcurrencyIncrease: unsafe fn(*mut DeferredPostJob_DeferredJobHandle),
    pub Join: unsafe fn(*mut DeferredPostJob_DeferredJobHandle),
    pub Cancel: unsafe fn(*mut DeferredPostJob_DeferredJobHandle),
    pub CancelAndDetach: unsafe fn(*mut DeferredPostJob_DeferredJobHandle),
    pub IsActive: unsafe fn(*mut DeferredPostJob_DeferredJobHandle) -> bool,
    pub IsValid: unsafe fn(*mut DeferredPostJob_DeferredJobHandle) -> bool,
    pub UpdatePriorityEnabled: unsafe fn(*const DeferredPostJob_DeferredJobHandle) -> bool,
    pub UpdatePriority: unsafe fn(*mut DeferredPostJob_DeferredJobHandle, TaskPriority),
}

pub static DeferredPostJob_DeferredJobHandle_VTABLE: rt::Const<
    (rt::VTable<DeferredPostJob_DeferredJobHandle_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredPostJob_DeferredJobHandle_vtable {
        destroy: DeferredPostJob_DeferredJobHandle::dtor,
        delete: |p0| unsafe {
            DeferredPostJob_DeferredJobHandle::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        NotifyConcurrencyIncrease: DeferredPostJob_DeferredJobHandle::NotifyConcurrencyIncrease,
        Join: DeferredPostJob_DeferredJobHandle::Join,
        Cancel: DeferredPostJob_DeferredJobHandle::Cancel,
        CancelAndDetach: DeferredPostJob_DeferredJobHandle::CancelAndDetach,
        IsActive: DeferredPostJob_DeferredJobHandle::IsActive,
        IsValid: DeferredPostJob_DeferredJobHandle::IsValid,
        UpdatePriorityEnabled: |p0| unsafe { JobHandle::UpdatePriorityEnabled(p0 as *const JobHandle) },
        UpdatePriority: |p0, p1| unsafe { JobHandle::UpdatePriority(p0 as *mut JobHandle, p1) },
    },
},));

impl DeferredPostJob_DeferredJobHandle {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, owner: *mut DeferredPostJob) {
        *(this as *mut JobHandle) = JobHandle::new();
        (*this).base.vptr = &raw const DeferredPostJob_DeferredJobHandle_VTABLE.0.0.slots as *const rt::Table;
        (*this).owner_ = owner;
        (*owner).deferred_handle_ = this;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).owner_.is_null() {
            (*(*this).owner_).deferred_handle_ = std::ptr::null_mut::<Self>();
        }
        JobHandle::dtor(this as *mut JobHandle);
    }

    #[inline]
    pub unsafe fn NotifyConcurrencyIncrease(this: *mut Self) {
        if !Self::real_handle(this).is_null() {
            let this_1 = Self::real_handle(this);
            ((**(this_1 as *const *const JobHandle_vtable)).NotifyConcurrencyIncrease)(this_1);
        }
        DeferredPostJob::NotifyConcurrencyIncrease((*this).owner_);
    }

    #[inline]
    pub unsafe fn Cancel(this: *mut Self) {
        Self::set_cancelled(this);
        if !Self::real_handle(this).is_null() {
            let this_1 = Self::real_handle(this);
            ((**(this_1 as *const *const JobHandle_vtable)).Cancel)(this_1);
        }
    }

    #[inline]
    pub unsafe fn Join(this: *mut Self) { rt::fatal!(V8_Fatal, c"unreachable code") }

    #[inline]
    pub unsafe fn CancelAndDetach(this: *mut Self) { rt::fatal!(V8_Fatal, c"unreachable code") }

    #[inline]
    pub unsafe fn IsActive(this: *mut Self) -> bool {
        !Self::real_handle(this).is_null() && {
            let this_1 = Self::real_handle(this);
            ((**(this_1 as *const *const JobHandle_vtable)).IsActive)(this_1)
        }
    }

    #[inline]
    pub unsafe fn IsValid(this: *mut Self) -> bool { DeferredPostJob::HandleIsValid((*this).owner_) }

    #[inline]
    pub unsafe fn ClearOwner(this: *mut Self) { (*this).owner_ = std::ptr::null_mut::<DeferredPostJob>(); }

    #[inline]
    pub unsafe fn real_handle(this: *mut Self) -> *mut JobHandle { (*(*this).owner_).real_handle_.get() }

    #[inline]
    pub unsafe fn set_cancelled(this: *mut Self) { (*(*this).owner_).was_cancelled_ = true; }
}

impl DeferredPostJob {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).deferred_handle_.is_null() {
            DeferredPostJob_DeferredJobHandle::ClearOwner((*this).deferred_handle_);
        }
        unique_ptr_JobHandle::__Cr_dtor_1a1d1(&raw mut (*this).real_handle_);
        __Cr_unique_ptr_JobTask_1a2db::__Cr_dtor_de31a(&raw mut (*this).job_task_);
    }

    #[inline]
    pub unsafe fn CreateJob(
        this: *mut Self,
        priority: TaskPriority,
        mut job_task: __Cr_unique_ptr_JobTask_1a2db,
    ) -> unique_ptr_JobHandle {
        let _job_task = rt::guard(&raw mut job_task);
        __Cr_unique_ptr_JobTask_1a2db::op_assign_unique_ptr_JobTask_ref(&raw mut (*this).job_task_, &raw mut job_task);
        (*this).priority_ = priority;
        unique_ptr_JobHandle::__Cr_new_T_192_5224d::<DeferredPostJob_DeferredJobHandle>(
            &mut rt::scoped(make_unique_DeferredJobHandle_0(this)).0,
        )
    }

    #[inline]
    pub unsafe fn NotifyConcurrencyIncrease(this: *mut Self) { (*this).do_post_ = true; }

    #[inline]
    pub unsafe fn IsPending(this: *mut Self) -> bool {
        !op_eq::<JobTask, __Cr_default_delete_b7b17<JobTask>>((*this).job_task_, std::ptr::null_mut::<rt::c_void>())
    }

    #[inline]
    pub unsafe fn DoRealPostJob(this: *mut Self, platform: *mut Platform) {
        if (*this).do_post_ {
            unique_ptr_JobHandle::op_assign_unique_ptr_JobHandle_ref(
                &raw mut (*this).real_handle_,
                &mut rt::scoped(Platform::PostJob(
                    platform,
                    (*this).priority_,
                    __Cr_unique_ptr_JobTask_1a2db::new(&raw mut (*this).job_task_),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_947eb.p() }),
                ))
                .0,
            );
        } else {
            unique_ptr_JobHandle::op_assign_unique_ptr_JobHandle_ref(
                &raw mut (*this).real_handle_,
                &mut rt::scoped(Platform::CreateJob(
                    platform,
                    (*this).priority_,
                    __Cr_unique_ptr_JobTask_1a2db::new(&raw mut (*this).job_task_),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cbc08.p() }),
                ))
                .0,
            );
        }
        if (*this).was_cancelled_ {
            let this_1 = (*this).real_handle_.op_arrow();
            ((**(this_1 as *const *const JobHandle_vtable)).Cancel)(this_1);
        }
    }

    #[inline]
    pub unsafe fn BlockUntilComplete(this: *mut Self) {
        // Join the handle pointed to by the deferred handle. This invalidates that
        // handle, but LazyCompileDispatcher still wants to be able to cancel the
        // job it posted, so clear the deferred handle to go back to relying on
        // was_cancelled for validity.
        let this_1 = (*this).real_handle_.op_arrow();
        ((**(this_1 as *const *const JobHandle_vtable)).Join)(this_1);
        unique_ptr_JobHandle::__Cr_op_assign_mutrtcvoid_290a4(
            &raw mut (*this).real_handle_,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn HandleIsValid(this: *mut Self) -> bool {
        !(*this).was_cancelled_ && (*this).real_handle_.to_bool() && {
            let this_1 = (*this).real_handle_.op_arrow();
            ((**(this_1 as *const *const JobHandle_vtable)).IsValid)(this_1)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatform {
    pub base: Platform,
    pub time_: f64,
    pub time_step_: f64,
    /// The posted JobTask.
    pub deferred_post_job_: DeferredPostJob,
    /// The posted idle task.
    pub idle_task_: unique_ptr_IdleTask,
    /// Protects idle_task_.
    pub idle_task_mutex_: Mutex,
    pub tracing_controller_: *mut TracingController,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatform_vtable {
    pub destroy: unsafe fn(*mut MockPlatform),
    pub delete: unsafe fn(*mut MockPlatform),
    pub GetPageAllocator: unsafe fn(*mut MockPlatform) -> *mut PageAllocator,
    pub GetThreadIsolatedAllocator: unsafe fn(*mut MockPlatform) -> *mut ThreadIsolatedAllocator,
    pub GetZeroSegmentSize: unsafe fn(*mut MockPlatform) -> usize,
    pub OnCriticalMemoryPressure: unsafe fn(*mut MockPlatform),
    pub NumberOfWorkerThreads: unsafe fn(*mut MockPlatform) -> i32,
    pub GetForegroundTaskRunner: unsafe fn(
        *mut MockPlatform,
        *mut crate::include::v8_isolate::Isolate,
        TaskPriority,
    ) -> shared_ptr<TaskRunner, *mut TaskRunner>,
    pub IdleTasksEnabled: unsafe fn(*mut MockPlatform, *mut crate::include::v8_isolate::Isolate) -> bool,
    pub CreateBoostablePriorityScope: unsafe fn(*mut MockPlatform) -> unique_ptr_ScopedBoostablePriority,
    pub CreateBlockingScope: unsafe fn(*mut MockPlatform, BlockingType) -> unique_ptr_ScopedBlockingCall,
    pub MonotonicallyIncreasingTime: unsafe fn(*mut MockPlatform) -> f64,
    pub CurrentClockTimeMilliseconds: unsafe fn(*mut MockPlatform) -> isize,
    pub CurrentClockTimeMillis: unsafe fn(*mut MockPlatform) -> f64,
    pub CurrentClockTimeMillisecondsHighResolution: unsafe fn(*mut MockPlatform) -> f64,
    pub GetStackTracePrinter: unsafe fn(*mut MockPlatform) -> Option<unsafe fn()>,
    pub GetTracingController: unsafe fn(*mut MockPlatform) -> *mut TracingController,
    pub DumpWithoutCrashing: unsafe fn(*mut MockPlatform),
    pub GetHighAllocationThroughputObserver: unsafe fn(*mut MockPlatform) -> *mut HighAllocationThroughputObserver,
    pub CreateJobImpl: unsafe fn(*mut MockPlatform, TaskPriority, usize, *const SourceLocation) -> unique_ptr_JobHandle,
    pub PostTaskOnWorkerThreadImpl: unsafe fn(*mut MockPlatform, TaskPriority, usize, *const SourceLocation),
    pub PostDelayedTaskOnWorkerThreadImpl:
        unsafe fn(*mut MockPlatform, TaskPriority, usize, f64, *const SourceLocation),
}

impl rt::Destroy for MockPlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockPlatform) { MockPlatform::dtor(this) }
}

pub static MockPlatform_VTABLE: rt::Const<(rt::VTable<MockPlatform_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MockPlatform_vtable {
        destroy: MockPlatform::dtor,
        delete: |p0| unsafe {
            MockPlatform::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetPageAllocator: MockPlatform::GetPageAllocator,
        GetThreadIsolatedAllocator: |p0| unsafe { Platform::GetThreadIsolatedAllocator(p0 as *mut Platform) },
        GetZeroSegmentSize: |p0| unsafe { Platform::GetZeroSegmentSize(p0 as *mut Platform) },
        OnCriticalMemoryPressure: |p0| unsafe { Platform::OnCriticalMemoryPressure(p0 as *mut Platform) },
        NumberOfWorkerThreads: MockPlatform::NumberOfWorkerThreads,
        GetForegroundTaskRunner: MockPlatform::GetForegroundTaskRunner,
        IdleTasksEnabled: MockPlatform::IdleTasksEnabled,
        CreateBoostablePriorityScope: |p0| unsafe { Platform::CreateBoostablePriorityScope(p0 as *mut Platform) },
        CreateBlockingScope: |p0, p1| unsafe { Platform::CreateBlockingScope(p0 as *mut Platform, p1) },
        MonotonicallyIncreasingTime: MockPlatform::MonotonicallyIncreasingTime,
        CurrentClockTimeMilliseconds: |p0| unsafe { Platform::CurrentClockTimeMilliseconds(p0 as *mut Platform) },
        CurrentClockTimeMillis: MockPlatform::CurrentClockTimeMillis,
        CurrentClockTimeMillisecondsHighResolution: |p0| unsafe {
            Platform::CurrentClockTimeMillisecondsHighResolution(p0 as *mut Platform)
        },
        GetStackTracePrinter: |p0| unsafe { Platform::GetStackTracePrinter(p0 as *mut Platform) },
        GetTracingController: MockPlatform::GetTracingController,
        DumpWithoutCrashing: |p0| unsafe { Platform::DumpWithoutCrashing(p0 as *mut Platform) },
        GetHighAllocationThroughputObserver: |p0| unsafe {
            Platform::GetHighAllocationThroughputObserver(p0 as *mut Platform)
        },
        CreateJobImpl: |p0, p1, p2, p3| unsafe { MockPlatform::CreateJobImpl(p0, p1, rt::same_bytes(p2), p3) },
        PostTaskOnWorkerThreadImpl: |p0, p1, p2, p3| unsafe {
            MockPlatform::PostTaskOnWorkerThreadImpl(p0, p1, rt::same_bytes(p2), p3)
        },
        PostDelayedTaskOnWorkerThreadImpl: |p0, p1, p2, p3, p4| unsafe {
            MockPlatform::PostDelayedTaskOnWorkerThreadImpl(p0, p1, rt::same_bytes(p2), p3, p4)
        },
    },
},));

impl MockPlatform {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut Platform) = Platform::new();
        (*this).base.vptr = &raw const MockPlatform_VTABLE.0.0.slots as *const rt::Table;
        (*this).time_ = 0.0;
        (*this).time_step_ = 0.0;
        (*this).deferred_post_job_ = DeferredPostJob::new();
        (*this).idle_task_ = unique_ptr_IdleTask::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        Mutex::ctor(&raw mut (*this).idle_task_mutex_);
        let this_1 = V8::GetCurrentPlatform();
        (*this).tracing_controller_ = ((**(this_1 as *const *const Platform_vtable)).GetTracingController)(this_1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MockPlatform_VTABLE.0.0.slots as *const rt::Table;
        {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(DeferredPostJob::HandleIsValid(
                        &raw mut (*this).deferred_post_job_,
                    )),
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
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                    .as_ptr(),
                                __size_: 72,
                                _of: std::marker::PhantomData,
                            },
                            199,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"deferred_post_job_.HandleIsValid()".as_ptr(),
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
            let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).idle_task_mutex_));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_2b251::<
                    IdleTask,
                    __Cr_default_delete_b7b17<IdleTask>,
                >(
                    &raw mut gtest_ar,
                    c"idle_task_".as_ptr(),
                    c"nullptr".as_ptr(),
                    &raw const (*this).idle_task_,
                    &std::ptr::null_mut::<rt::c_void>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            201,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
        }
        Mutex::dtor(&raw mut (*this).idle_task_mutex_);
        unique_ptr_IdleTask::__Cr_dtor_29736(&raw mut (*this).idle_task_);
        DeferredPostJob::dtor(&raw mut (*this).deferred_post_job_);
        Platform::dtor(this as *mut Platform);
    }

    #[inline]
    pub unsafe fn GetPageAllocator(this: *mut Self) -> *mut PageAllocator {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    #[inline]
    pub unsafe fn NumberOfWorkerThreads(this: *mut Self) -> i32 { 1 }

    #[inline]
    pub unsafe fn GetForegroundTaskRunner(
        this: *mut Self,
        isolate: *mut crate::include::v8_isolate::Isolate,
        priority: TaskPriority,
    ) -> shared_ptr<TaskRunner, *mut TaskRunner> {
        shared_ptr::<TaskRunner, *mut TaskRunner>::__Cr_new_T_418_2498b::<MockPlatform_MockForegroundTaskRunner>(
            &mut rt::scoped(make_shared_1d71(this)).0,
        )
    }

    #[inline]
    pub unsafe fn PostTaskOnWorkerThreadImpl(
        this: *mut Self,
        priority: TaskPriority,
        mut task: __Cr_unique_ptr_Task_abff1,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn PostDelayedTaskOnWorkerThreadImpl(
        this: *mut Self,
        priority: TaskPriority,
        mut task: __Cr_unique_ptr_Task_abff1,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn IdleTasksEnabled(this: *mut Self, isolate: *mut crate::include::v8_isolate::Isolate) -> bool { true }

    #[inline]
    pub unsafe fn CreateJobImpl(
        this: *mut Self,
        priority: TaskPriority,
        mut job_task: __Cr_unique_ptr_JobTask_1a2db,
        location: *const SourceLocation,
    ) -> unique_ptr_JobHandle {
        let _job_task = rt::guard(&raw mut job_task);
        DeferredPostJob::CreateJob(
            &raw mut (*this).deferred_post_job_,
            priority,
            __Cr_unique_ptr_JobTask_1a2db::new(&raw mut job_task),
        )
    }

    #[inline]
    pub unsafe fn MonotonicallyIncreasingTime(this: *mut Self) -> f64 {
        (*this).time_ += (*this).time_step_;
        (*this).time_
    }

    #[inline]
    pub unsafe fn CurrentClockTimeMillis(this: *mut Self) -> f64 {
        (*this).time_ * TimeConstants::kMillisecondsPerSecond as f64
    }

    #[inline]
    pub unsafe fn GetTracingController(this: *mut Self) -> *mut TracingController { (*this).tracing_controller_ }

    #[inline]
    pub unsafe fn RunIdleTask(this: *mut Self, deadline_in_seconds: f64, time_step: f64) {
        (*this).time_step_ = time_step;
        let mut task = unique_ptr_IdleTask::new_157();
        let _task = rt::guard(&raw mut task);
        {
            let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).idle_task_mutex_));
            unique_ptr_IdleTask::swap(&raw mut task, &raw mut (*this).idle_task_);
        }
        let this_1 = task.op_arrow();
        ((**(this_1 as *const *const IdleTask_vtable)).Run)(this_1, deadline_in_seconds);
    }

    #[inline]
    pub unsafe fn IdleTaskPending(this: *mut Self) -> bool {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).idle_task_mutex_));
        !op_eq::<IdleTask, __Cr_default_delete_b7b17<IdleTask>>((*this).idle_task_, std::ptr::null_mut::<rt::c_void>())
    }

    #[inline]
    pub unsafe fn JobTaskPending(this: *mut Self) -> bool {
        DeferredPostJob::IsPending(&raw mut (*this).deferred_post_job_)
    }

    #[inline]
    pub unsafe fn RunJobTasksAndBlock(this: *mut Self, platform: *mut Platform) {
        DeferredPostJob::DoRealPostJob(&raw mut (*this).deferred_post_job_, platform);
        DeferredPostJob::BlockUntilComplete(&raw mut (*this).deferred_post_job_);
    }

    #[inline]
    pub unsafe fn RunJobTasks(this: *mut Self, platform: *mut Platform) {
        DeferredPostJob::DoRealPostJob(&raw mut (*this).deferred_post_job_, platform);
    }

    #[inline]
    pub unsafe fn BlockUntilComplete(this: *mut Self) {
        DeferredPostJob::BlockUntilComplete(&raw mut (*this).deferred_post_job_);
    }

    #[inline]
    pub unsafe fn ClearIdleTask(this: *mut Self) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).idle_task_mutex_));
        rt::check!(
            !op_eq::<IdleTask, __Cr_default_delete_b7b17<IdleTask>>(
                (*this).idle_task_,
                std::ptr::null_mut::<rt::c_void>()
            ),
            V8_Fatal,
            c"(idle_task_) != nullptr"
        );
        unique_ptr_IdleTask::reset_IdleTask_ptr(&raw mut (*this).idle_task_, std::ptr::null_mut::<IdleTask>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatform_MockForegroundTaskRunner_vtable {
    pub IdleTasksEnabled: unsafe fn(*mut MockPlatform_MockForegroundTaskRunner) -> bool,
    pub NonNestableTasksEnabled: unsafe fn(*const MockPlatform_MockForegroundTaskRunner) -> bool,
    pub NonNestableDelayedTasksEnabled: unsafe fn(*const MockPlatform_MockForegroundTaskRunner) -> bool,
    pub destroy: unsafe fn(*mut MockPlatform_MockForegroundTaskRunner),
    pub delete: unsafe fn(*mut MockPlatform_MockForegroundTaskRunner),
    pub PostTaskImpl: unsafe fn(*mut MockPlatform_MockForegroundTaskRunner, usize, *const SourceLocation),
    pub PostNonNestableTaskImpl: unsafe fn(*mut MockPlatform_MockForegroundTaskRunner, usize, *const SourceLocation),
    pub PostDelayedTaskImpl: unsafe fn(*mut MockPlatform_MockForegroundTaskRunner, usize, f64, *const SourceLocation),
    pub PostNonNestableDelayedTaskImpl:
        unsafe fn(*mut MockPlatform_MockForegroundTaskRunner, usize, f64, *const SourceLocation),
    pub PostIdleTaskImpl: unsafe fn(*mut MockPlatform_MockForegroundTaskRunner, usize, *const SourceLocation),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatform_MockForegroundTaskRunner {
    pub base: TaskRunner,
    pub platform_: *mut MockPlatform,
}

pub static MockPlatform_MockForegroundTaskRunner_VTABLE: rt::Const<(
    rt::VTable<MockPlatform_MockForegroundTaskRunner_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MockPlatform_MockForegroundTaskRunner_vtable {
        IdleTasksEnabled: MockPlatform_MockForegroundTaskRunner::IdleTasksEnabled,
        NonNestableTasksEnabled: MockPlatform_MockForegroundTaskRunner::NonNestableTasksEnabled,
        NonNestableDelayedTasksEnabled: |p0| unsafe {
            TaskRunner::NonNestableDelayedTasksEnabled(p0 as *const TaskRunner)
        },
        destroy: MockPlatform_MockForegroundTaskRunner::dtor,
        delete: |p0| unsafe {
            MockPlatform_MockForegroundTaskRunner::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        PostTaskImpl: |p0, p1, p2| unsafe {
            MockPlatform_MockForegroundTaskRunner::PostTaskImpl(p0, rt::same_bytes(p1), p2)
        },
        PostNonNestableTaskImpl: |p0, p1, p2| unsafe {
            MockPlatform_MockForegroundTaskRunner::PostNonNestableTaskImpl(p0, rt::same_bytes(p1), p2)
        },
        PostDelayedTaskImpl: |p0, p1, p2, p3| unsafe {
            MockPlatform_MockForegroundTaskRunner::PostDelayedTaskImpl(p0, rt::same_bytes(p1), p2, p3)
        },
        PostNonNestableDelayedTaskImpl: |p0, p1, p2, p3| unsafe {
            TaskRunner::PostNonNestableDelayedTaskImpl(p0 as *mut TaskRunner, rt::same_bytes(p1), p2, p3)
        },
        PostIdleTaskImpl: |p0, p1, p2| unsafe {
            MockPlatform_MockForegroundTaskRunner::PostIdleTaskImpl(p0, rt::same_bytes(p1), p2)
        },
    },
},));

impl MockPlatform_MockForegroundTaskRunner {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TaskRunner::dtor(this as *mut TaskRunner); }

    #[inline]
    pub unsafe fn new(platform: *mut MockPlatform) -> Self {
        let mut this = Self { base: TaskRunner::new(), platform_: platform };
        this.base.vptr = &raw const MockPlatform_MockForegroundTaskRunner_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn PostTaskImpl(this: *mut Self, mut p1: __Cr_unique_ptr_Task_abff1, p2: *const SourceLocation) {
        let _unnamed = rt::guard(&raw mut p1);
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn PostNonNestableTaskImpl(
        this: *mut Self,
        mut p1: __Cr_unique_ptr_Task_abff1,
        p2: *const SourceLocation,
    ) {
        let _unnamed = rt::guard(&raw mut p1);
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn PostDelayedTaskImpl(
        this: *mut Self,
        mut p1: __Cr_unique_ptr_Task_abff1,
        p2: f64,
        p3: *const SourceLocation,
    ) {
        let _unnamed = rt::guard(&raw mut p1);
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn PostIdleTaskImpl(this: *mut Self, mut task: unique_ptr_IdleTask, p2: *const SourceLocation) {
        let _task = rt::guard(&raw mut task);
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(*this).platform_).idle_task_mutex_));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_eq::<IdleTask, __Cr_default_delete_b7b17<IdleTask>>(
                    (*(*this).platform_).idle_task_,
                    std::ptr::null_mut::<rt::c_void>(),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        309,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform_->idle_task_ == nullptr".as_ptr(),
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
        unique_ptr_IdleTask::op_assign_unique_ptr_IdleTask_ref(&raw mut (*(*this).platform_).idle_task_, &raw mut task);
    }

    #[inline]
    pub unsafe fn IdleTasksEnabled(this: *mut Self) -> bool { true }

    #[inline]
    pub unsafe fn NonNestableTasksEnabled(this: *const Self) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest_Construct_Test {
    pub base: LazyCompileDispatcherTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest_Construct_Test_vtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTest_Construct_Test),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTest_Construct_Test),
    pub SetUp: unsafe fn(*mut LazyCompileDispatcherTest_Construct_Test),
    pub TearDown: unsafe fn(*mut LazyCompileDispatcherTest_Construct_Test),
    pub TestBody: unsafe fn(*mut LazyCompileDispatcherTest_Construct_Test),
    pub Setup: unsafe fn(*mut LazyCompileDispatcherTest_Construct_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LazyCompileDispatcherTest_Construct_Test_VTABLE: rt::Const<(
    rt::VTable<LazyCompileDispatcherTest_Construct_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LazyCompileDispatcherTest_Construct_Test_vtable {
        destroy: LazyCompileDispatcherTest_Construct_Test::dtor,
        delete: |p0| unsafe {
            LazyCompileDispatcherTest_Construct_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LazyCompileDispatcherTest_Construct_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LazyCompileDispatcherTest_Construct_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LazyCompileDispatcherTest::ctor(this as *mut LazyCompileDispatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const LazyCompileDispatcherTest_Construct_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(platform, MockPlatform);
        MockPlatform::ctor(platform);
        let _platform = rt::guard(platform);
        rt::local!(dispatcher, LazyCompileDispatcher);
        LazyCompileDispatcher::ctor(
            dispatcher,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            platform as *mut Platform,
            (*v8_flags.p()).stack_size.to_i32() as usize,
        );
        let _dispatcher = rt::guard(dispatcher);
        LazyCompileDispatcher::AbortAll(dispatcher);
    }
}

pub static LazyCompileDispatcherTest_Construct_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LazyCompileDispatcherTest_Construct_Test_test_info_() {
    *LazyCompileDispatcherTest_Construct_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_10c9);
            string::ctor_0(t_1.p(), c"LazyCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Construct".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        338,
                    );
                    t_2.live()
                },
                GetTypeId_LazyCompileDispatcherTest(),
                SuiteApiResolver::<LazyCompileDispatcherTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_0c6fd(
                    c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                    338,
                ),
                SuiteApiResolver::<LazyCompileDispatcherTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6f5f0(
                    c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                    338,
                ),
                unique_ptr_10c9::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LazyCompileDispatcherTest_Construct_Test>>(
                        TestFactoryImpl::<LazyCompileDispatcherTest_Construct_Test>::internal_new_920d0(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LazyCompileDispatcherTest_Construct_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LazyCompileDispatcherTest::dtor(this as *mut LazyCompileDispatcherTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest_IsEnqueued_Test {
    pub base: LazyCompileDispatcherTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest_IsEnqueued_Test_vtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTest_IsEnqueued_Test),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTest_IsEnqueued_Test),
    pub SetUp: unsafe fn(*mut LazyCompileDispatcherTest_IsEnqueued_Test),
    pub TearDown: unsafe fn(*mut LazyCompileDispatcherTest_IsEnqueued_Test),
    pub TestBody: unsafe fn(*mut LazyCompileDispatcherTest_IsEnqueued_Test),
    pub Setup: unsafe fn(*mut LazyCompileDispatcherTest_IsEnqueued_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LazyCompileDispatcherTest_IsEnqueued_Test_VTABLE: rt::Const<(
    rt::VTable<LazyCompileDispatcherTest_IsEnqueued_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LazyCompileDispatcherTest_IsEnqueued_Test_vtable {
        destroy: LazyCompileDispatcherTest_IsEnqueued_Test::dtor,
        delete: |p0| unsafe {
            LazyCompileDispatcherTest_IsEnqueued_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LazyCompileDispatcherTest_IsEnqueued_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LazyCompileDispatcherTest_IsEnqueued_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LazyCompileDispatcherTest::ctor(this as *mut LazyCompileDispatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const LazyCompileDispatcherTest_IsEnqueued_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(platform, MockPlatform);
        MockPlatform::ctor(platform);
        let _platform = rt::guard(platform);
        rt::local!(dispatcher, LazyCompileDispatcher);
        LazyCompileDispatcher::ctor(
            dispatcher,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            platform as *mut Platform,
            (*v8_flags.p()).stack_size.to_i32() as usize,
        );
        let _dispatcher = rt::guard(dispatcher);
        let shared = CreateSharedFunctionInfo(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ScriptResource>(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
                )),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        350,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(LazyCompileDispatcher::IsEnqueued(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        351,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared)".as_ptr(),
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
        LazyCompileDispatcherTest::EnqueueUnoptimizedCompileJob(
            dispatcher,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            shared,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LazyCompileDispatcher::IsEnqueued(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        355,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared)".as_ptr(),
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
        LazyCompileDispatcher::AbortAll(dispatcher);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LazyCompileDispatcher::IsEnqueued(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        358,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::IdleTaskPending(platform)),
                expected_result: false,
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        360,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::JobTaskPending(platform)),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        361,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.JobTaskPending()".as_ptr(),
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

pub static LazyCompileDispatcherTest_IsEnqueued_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LazyCompileDispatcherTest_IsEnqueued_Test_test_info_() {
    *LazyCompileDispatcherTest_IsEnqueued_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_d5a6);
            string::ctor_0(t_1.p(), c"LazyCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"IsEnqueued".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        344,
                    );
                    t_2.live()
                },
                GetTypeId_LazyCompileDispatcherTest(),
                SuiteApiResolver::<LazyCompileDispatcherTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_0c6fd(
                    c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                    344,
                ),
                SuiteApiResolver::<LazyCompileDispatcherTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6f5f0(
                    c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                    344,
                ),
                unique_ptr_d5a6::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LazyCompileDispatcherTest_IsEnqueued_Test>>(
                        TestFactoryImpl::<LazyCompileDispatcherTest_IsEnqueued_Test>::internal_new_3c603(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LazyCompileDispatcherTest_IsEnqueued_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LazyCompileDispatcherTest::dtor(this as *mut LazyCompileDispatcherTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest_FinishNow_Test {
    pub base: LazyCompileDispatcherTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest_FinishNow_Test_vtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTest_FinishNow_Test),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTest_FinishNow_Test),
    pub SetUp: unsafe fn(*mut LazyCompileDispatcherTest_FinishNow_Test),
    pub TearDown: unsafe fn(*mut LazyCompileDispatcherTest_FinishNow_Test),
    pub TestBody: unsafe fn(*mut LazyCompileDispatcherTest_FinishNow_Test),
    pub Setup: unsafe fn(*mut LazyCompileDispatcherTest_FinishNow_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LazyCompileDispatcherTest_FinishNow_Test_VTABLE: rt::Const<(
    rt::VTable<LazyCompileDispatcherTest_FinishNow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LazyCompileDispatcherTest_FinishNow_Test_vtable {
        destroy: LazyCompileDispatcherTest_FinishNow_Test::dtor,
        delete: |p0| unsafe {
            LazyCompileDispatcherTest_FinishNow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LazyCompileDispatcherTest_FinishNow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LazyCompileDispatcherTest_FinishNow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LazyCompileDispatcherTest::ctor(this as *mut LazyCompileDispatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const LazyCompileDispatcherTest_FinishNow_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(platform, MockPlatform);
        MockPlatform::ctor(platform);
        let _platform = rt::guard(platform);
        rt::local!(dispatcher, LazyCompileDispatcher);
        LazyCompileDispatcher::ctor(
            dispatcher,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            platform as *mut Platform,
            (*v8_flags.p()).stack_size.to_i32() as usize,
        );
        let _dispatcher = rt::guard(dispatcher);
        let shared = CreateSharedFunctionInfo(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ScriptResource>(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
                )),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        370,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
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
        LazyCompileDispatcherTest::EnqueueUnoptimizedCompileJob(
            dispatcher,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            shared,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LazyCompileDispatcher::FinishNow(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        374,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.FinishNow(shared)".as_ptr(),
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
        // Finishing removes the SFI from the queue.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LazyCompileDispatcher::IsEnqueued(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
                )),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        376,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        377,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::IdleTaskPending(platform)),
                expected_result: false,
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        379,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
                return;
            }
        }
        LazyCompileDispatcher::AbortAll(dispatcher);
    }
}

pub static LazyCompileDispatcherTest_FinishNow_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LazyCompileDispatcherTest_FinishNow_Test_test_info_() {
    *LazyCompileDispatcherTest_FinishNow_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_2d0a);
            string::ctor_0(t_1.p(), c"LazyCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"FinishNow".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        364,
                    );
                    t_2.live()
                },
                GetTypeId_LazyCompileDispatcherTest(),
                SuiteApiResolver::<LazyCompileDispatcherTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_0c6fd(
                    c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                    364,
                ),
                SuiteApiResolver::<LazyCompileDispatcherTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6f5f0(
                    c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                    364,
                ),
                unique_ptr_2d0a::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LazyCompileDispatcherTest_FinishNow_Test>>(
                        TestFactoryImpl::<LazyCompileDispatcherTest_FinishNow_Test>::internal_new_630ad(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LazyCompileDispatcherTest_FinishNow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LazyCompileDispatcherTest::dtor(this as *mut LazyCompileDispatcherTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest_CompileAndFinalize_Test {
    pub base: LazyCompileDispatcherTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest_CompileAndFinalize_Test_vtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTest_CompileAndFinalize_Test),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTest_CompileAndFinalize_Test),
    pub SetUp: unsafe fn(*mut LazyCompileDispatcherTest_CompileAndFinalize_Test),
    pub TearDown: unsafe fn(*mut LazyCompileDispatcherTest_CompileAndFinalize_Test),
    pub TestBody: unsafe fn(*mut LazyCompileDispatcherTest_CompileAndFinalize_Test),
    pub Setup:
        unsafe fn(*mut LazyCompileDispatcherTest_CompileAndFinalize_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LazyCompileDispatcherTest_CompileAndFinalize_Test_VTABLE: rt::Const<(
    rt::VTable<LazyCompileDispatcherTest_CompileAndFinalize_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LazyCompileDispatcherTest_CompileAndFinalize_Test_vtable {
        destroy: LazyCompileDispatcherTest_CompileAndFinalize_Test::dtor,
        delete: |p0| unsafe {
            LazyCompileDispatcherTest_CompileAndFinalize_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LazyCompileDispatcherTest_CompileAndFinalize_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LazyCompileDispatcherTest_CompileAndFinalize_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LazyCompileDispatcherTest::ctor(this as *mut LazyCompileDispatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const LazyCompileDispatcherTest_CompileAndFinalize_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(platform, MockPlatform);
        MockPlatform::ctor(platform);
        let _platform = rt::guard(platform);
        rt::local!(dispatcher, LazyCompileDispatcher);
        LazyCompileDispatcher::ctor(
            dispatcher,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            platform as *mut Platform,
            (*v8_flags.p()).stack_size.to_i32() as usize,
        );
        let _dispatcher = rt::guard(dispatcher);
        let shared = CreateSharedFunctionInfo(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ScriptResource>(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
                )),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        389,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(MockPlatform::IdleTaskPending(platform)),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        390,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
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
        LazyCompileDispatcherTest::EnqueueUnoptimizedCompileJob(
            dispatcher,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            shared,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::JobTaskPending(platform)),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        393,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.JobTaskPending()".as_ptr(),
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
        // Run compile steps.
        MockPlatform::RunJobTasksAndBlock(platform, V8::GetCurrentPlatform());
        // Since we haven't yet finalized the job, it should be enqueued for
        // finalization and waiting for an idle task.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        400,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::IdleTaskPending(platform)),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        401,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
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
        MockPlatform::RunIdleTask(platform, 1000.0, 0.0);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LazyCompileDispatcher::IsEnqueued(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
                )),
                expected_result: false,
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        404,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: true,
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        405,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::JobTaskPending(platform)),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        406,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.JobTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::IdleTaskPending(platform)),
                expected_result: false,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, string);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        407,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
                return;
            }
        }
        LazyCompileDispatcher::AbortAll(dispatcher);
    }
}

pub static LazyCompileDispatcherTest_CompileAndFinalize_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LazyCompileDispatcherTest_CompileAndFinalize_Test_test_info_() {
    *LazyCompileDispatcherTest_CompileAndFinalize_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8ab6);
        string::ctor_0(t_1.p(), c"LazyCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompileAndFinalize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    383,
                );
                t_2.live()
            },
            GetTypeId_LazyCompileDispatcherTest(),
            SuiteApiResolver::<LazyCompileDispatcherTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_0c6fd(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                383,
            ),
            SuiteApiResolver::<LazyCompileDispatcherTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6f5f0(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                383,
            ),
            unique_ptr_8ab6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LazyCompileDispatcherTest_CompileAndFinalize_Test>>(
                    TestFactoryImpl::<LazyCompileDispatcherTest_CompileAndFinalize_Test>::internal_new_c2da8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LazyCompileDispatcherTest_CompileAndFinalize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LazyCompileDispatcherTest::dtor(this as *mut LazyCompileDispatcherTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest_IdleTaskNoIdleTime_Test {
    pub base: LazyCompileDispatcherTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest_IdleTaskNoIdleTime_Test_vtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTest_IdleTaskNoIdleTime_Test),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTest_IdleTaskNoIdleTime_Test),
    pub SetUp: unsafe fn(*mut LazyCompileDispatcherTest_IdleTaskNoIdleTime_Test),
    pub TearDown: unsafe fn(*mut LazyCompileDispatcherTest_IdleTaskNoIdleTime_Test),
    pub TestBody: unsafe fn(*mut LazyCompileDispatcherTest_IdleTaskNoIdleTime_Test),
    pub Setup:
        unsafe fn(*mut LazyCompileDispatcherTest_IdleTaskNoIdleTime_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LazyCompileDispatcherTest_IdleTaskNoIdleTime_Test_VTABLE: rt::Const<(
    rt::VTable<LazyCompileDispatcherTest_IdleTaskNoIdleTime_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LazyCompileDispatcherTest_IdleTaskNoIdleTime_Test_vtable {
        destroy: LazyCompileDispatcherTest_IdleTaskNoIdleTime_Test::dtor,
        delete: |p0| unsafe {
            LazyCompileDispatcherTest_IdleTaskNoIdleTime_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LazyCompileDispatcherTest_IdleTaskNoIdleTime_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LazyCompileDispatcherTest_IdleTaskNoIdleTime_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LazyCompileDispatcherTest::ctor(this as *mut LazyCompileDispatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const LazyCompileDispatcherTest_IdleTaskNoIdleTime_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(platform, MockPlatform);
        MockPlatform::ctor(platform);
        let _platform = rt::guard(platform);
        rt::local!(dispatcher, LazyCompileDispatcher);
        LazyCompileDispatcher::ctor(
            dispatcher,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            platform as *mut Platform,
            (*v8_flags.p()).stack_size.to_i32() as usize,
        );
        let _dispatcher = rt::guard(dispatcher);
        let shared = CreateSharedFunctionInfo(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ScriptResource>(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
                )),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        417,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(MockPlatform::IdleTaskPending(platform)),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        418,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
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
        LazyCompileDispatcherTest::EnqueueUnoptimizedCompileJob(
            dispatcher,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            shared,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"dispatcher.pending_background_jobs_.size()".as_ptr(),
                c"1u".as_ptr(),
                &vector_Job_ptr::size(&raw const (*dispatcher).pending_background_jobs_),
                &1,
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
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        423,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"dispatcher.finalizable_jobs_.size()".as_ptr(),
                c"0u".as_ptr(),
                &vector_Job_ptr::size(&raw const (*dispatcher).finalizable_jobs_),
                &0,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        424,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
                return;
            }
        }
        // Run compile steps.
        MockPlatform::RunJobTasksAndBlock(platform, V8::GetCurrentPlatform());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"dispatcher.pending_background_jobs_.size()".as_ptr(),
                c"0u".as_ptr(),
                &vector_Job_ptr::size(&raw const (*dispatcher).pending_background_jobs_),
                &0,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        431,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"dispatcher.finalizable_jobs_.size()".as_ptr(),
                c"1u".as_ptr(),
                &vector_Job_ptr::size(&raw const (*dispatcher).finalizable_jobs_),
                &1,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        432,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_atomic_State_State(
                &raw mut gtest_ar,
                c"dispatcher.GetJobFor(shared, base::MutexGuard(&dispatcher.mutex_))->state".as_ptr(),
                c"LazyCompileDispatcher::Job::State::kReadyToFinalize".as_ptr(),
                &raw const (*LazyCompileDispatcher::GetJobFor(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
                    &rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex_)).0,
                ))
                .state,
                &lazy_compile_dispatcher_job_state::kReadyToFinalize,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        435,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::IdleTaskPending(platform)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_27, string);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_26.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        436,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_27.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_27.live()
                        }),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
                return;
            }
        }
        // Grant no idle time and have time advance beyond it in one step.
        MockPlatform::RunIdleTask(platform, 0.0, 1.0);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LazyCompileDispatcher::IsEnqueued(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        441,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_31.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_32, Message);
                    rt::temp!(t_35, string);
                    rt::temp!(t_34, AssertHelper);
                    Message::ctor(t_32.p());
                    let a_33 = t_32.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_34.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        442,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_35.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_35.live()
                        }),
                    );
                    AssertHelper::op_assign(t_34.live(), a_33);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::IdleTaskPending(platform)),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_36, Message);
                    rt::temp!(t_39, string);
                    rt::temp!(t_38, AssertHelper);
                    Message::ctor(t_36.p());
                    let a_37 = t_36.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_38.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        443,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_39.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_39.live()
                        }),
                    );
                    AssertHelper::op_assign(t_38.live(), a_37);
                }
                return;
            }
        }
        // Job should be ready to finalize.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"dispatcher.pending_background_jobs_.size()".as_ptr(),
                c"0u".as_ptr(),
                &vector_Job_ptr::size(&raw const (*dispatcher).pending_background_jobs_),
                &0,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        446,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_atomic_State_State(
                &raw mut gtest_ar,
                c"dispatcher.GetJobFor(shared, base::MutexGuard(&dispatcher.mutex_))->state".as_ptr(),
                c"LazyCompileDispatcher::Job::State::kReadyToFinalize".as_ptr(),
                &raw const (*LazyCompileDispatcher::GetJobFor(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
                    &rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex_)).0,
                ))
                .state,
                &lazy_compile_dispatcher_job_state::kReadyToFinalize,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        450,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
                return;
            }
        }
        // Now grant a lot of idle time and freeze time.
        MockPlatform::RunIdleTask(platform, 1000.0, 0.0);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LazyCompileDispatcher::IsEnqueued(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
                )),
                expected_result: false,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_49, string);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_48.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        455,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_49.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_49.live()
                        }),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_50, Message);
                    rt::temp!(t_53, string);
                    rt::temp!(t_52, AssertHelper);
                    Message::ctor(t_50.p());
                    let a_51 = t_50.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_52.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        456,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_53.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_53.live()
                        }),
                    );
                    AssertHelper::op_assign(t_52.live(), a_51);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::IdleTaskPending(platform)),
                expected_result: false,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_54, Message);
                    rt::temp!(t_57, string);
                    rt::temp!(t_56, AssertHelper);
                    Message::ctor(t_54.p());
                    let a_55 = t_54.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_56.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        457,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_57.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_57.live()
                        }),
                    );
                    AssertHelper::op_assign(t_56.live(), a_55);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::JobTaskPending(platform)),
                expected_result: false,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_61, string);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_60.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        458,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_61.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.JobTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_61.live()
                        }),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
                return;
            }
        }
        LazyCompileDispatcher::AbortAll(dispatcher);
    }
}

pub static LazyCompileDispatcherTest_IdleTaskNoIdleTime_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LazyCompileDispatcherTest_IdleTaskNoIdleTime_Test_test_info_() {
    *LazyCompileDispatcherTest_IdleTaskNoIdleTime_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0f9d);
        string::ctor_0(t_1.p(), c"LazyCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IdleTaskNoIdleTime".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    411,
                );
                t_2.live()
            },
            GetTypeId_LazyCompileDispatcherTest(),
            SuiteApiResolver::<LazyCompileDispatcherTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_0c6fd(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                411,
            ),
            SuiteApiResolver::<LazyCompileDispatcherTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6f5f0(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                411,
            ),
            unique_ptr_0f9d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LazyCompileDispatcherTest_IdleTaskNoIdleTime_Test>>(
                    TestFactoryImpl::<LazyCompileDispatcherTest_IdleTaskNoIdleTime_Test>::internal_new_40481(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LazyCompileDispatcherTest_IdleTaskNoIdleTime_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LazyCompileDispatcherTest::dtor(this as *mut LazyCompileDispatcherTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest_IdleTaskSmallIdleTime_Test {
    pub base: LazyCompileDispatcherTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest_IdleTaskSmallIdleTime_Test_vtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTest_IdleTaskSmallIdleTime_Test),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTest_IdleTaskSmallIdleTime_Test),
    pub SetUp: unsafe fn(*mut LazyCompileDispatcherTest_IdleTaskSmallIdleTime_Test),
    pub TearDown: unsafe fn(*mut LazyCompileDispatcherTest_IdleTaskSmallIdleTime_Test),
    pub TestBody: unsafe fn(*mut LazyCompileDispatcherTest_IdleTaskSmallIdleTime_Test),
    pub Setup:
        unsafe fn(*mut LazyCompileDispatcherTest_IdleTaskSmallIdleTime_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LazyCompileDispatcherTest_IdleTaskSmallIdleTime_Test_VTABLE: rt::Const<(
    rt::VTable<LazyCompileDispatcherTest_IdleTaskSmallIdleTime_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LazyCompileDispatcherTest_IdleTaskSmallIdleTime_Test_vtable {
        destroy: LazyCompileDispatcherTest_IdleTaskSmallIdleTime_Test::dtor,
        delete: |p0| unsafe {
            LazyCompileDispatcherTest_IdleTaskSmallIdleTime_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LazyCompileDispatcherTest_IdleTaskSmallIdleTime_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LazyCompileDispatcherTest_IdleTaskSmallIdleTime_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LazyCompileDispatcherTest::ctor(this as *mut LazyCompileDispatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const LazyCompileDispatcherTest_IdleTaskSmallIdleTime_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(platform, MockPlatform);
        MockPlatform::ctor(platform);
        let _platform = rt::guard(platform);
        rt::local!(dispatcher, LazyCompileDispatcher);
        LazyCompileDispatcher::ctor(
            dispatcher,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            platform as *mut Platform,
            (*v8_flags.p()).stack_size.to_i32() as usize,
        );
        let _dispatcher = rt::guard(dispatcher);
        let shared_1 = CreateSharedFunctionInfo(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ScriptResource>(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared_1.internal_op_arrow_const_e867b().op_arrow(),
                )),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        468,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_1->is_compiled()".as_ptr(),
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
        let shared_2 = CreateSharedFunctionInfo(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ScriptResource>(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared_2.internal_op_arrow_const_e867b().op_arrow(),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        471,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_2->is_compiled()".as_ptr(),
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
        LazyCompileDispatcherTest::EnqueueUnoptimizedCompileJob(
            dispatcher,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            shared_1,
        );
        LazyCompileDispatcherTest::EnqueueUnoptimizedCompileJob(
            dispatcher,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            shared_2,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"dispatcher.pending_background_jobs_.size()".as_ptr(),
                c"2u".as_ptr(),
                &vector_Job_ptr::size(&raw const (*dispatcher).pending_background_jobs_),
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
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        477,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"dispatcher.finalizable_jobs_.size()".as_ptr(),
                c"0u".as_ptr(),
                &vector_Job_ptr::size(&raw const (*dispatcher).finalizable_jobs_),
                &0,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        478,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
                return;
            }
        }
        // Run compile steps.
        MockPlatform::RunJobTasksAndBlock(platform, V8::GetCurrentPlatform());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"dispatcher.pending_background_jobs_.size()".as_ptr(),
                c"0u".as_ptr(),
                &vector_Job_ptr::size(&raw const (*dispatcher).pending_background_jobs_),
                &0,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        485,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"dispatcher.finalizable_jobs_.size()".as_ptr(),
                c"2u".as_ptr(),
                &vector_Job_ptr::size(&raw const (*dispatcher).finalizable_jobs_),
                &2,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        486,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_atomic_State_State(
                &raw mut gtest_ar,
                c"dispatcher.GetJobFor(shared_1, base::MutexGuard(&dispatcher.mutex_)) ->state".as_ptr(),
                c"LazyCompileDispatcher::Job::State::kReadyToFinalize".as_ptr(),
                &raw const (*LazyCompileDispatcher::GetJobFor(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared_1),
                    &rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex_)).0,
                ))
                .state,
                &lazy_compile_dispatcher_job_state::kReadyToFinalize,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        490,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_atomic_State_State(
                &raw mut gtest_ar,
                c"dispatcher.GetJobFor(shared_2, base::MutexGuard(&dispatcher.mutex_)) ->state".as_ptr(),
                c"LazyCompileDispatcher::Job::State::kReadyToFinalize".as_ptr(),
                &raw const (*LazyCompileDispatcher::GetJobFor(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared_2),
                    &rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex_)).0,
                ))
                .state,
                &lazy_compile_dispatcher_job_state::kReadyToFinalize,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        494,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::IdleTaskPending(platform)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_30, string);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_29.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        495,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_30.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_30.live()
                        }),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
                return;
            }
        }
        // Grant a small anount of idle time and have time advance beyond it in one
        // step.
        MockPlatform::RunIdleTask(platform, 2.0, 1.0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"dispatcher.pending_background_jobs_.size()".as_ptr(),
                c"0u".as_ptr(),
                &vector_Job_ptr::size(&raw const (*dispatcher).pending_background_jobs_),
                &0,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        503,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"dispatcher.finalizable_jobs_.size()".as_ptr(),
                c"1u".as_ptr(),
                &vector_Job_ptr::size(&raw const (*dispatcher).finalizable_jobs_),
                &1,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        504,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
                return;
            }
        }
        if LazyCompileDispatcher::IsEnqueued(
            dispatcher,
            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared_1),
        ) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_atomic_State_State(
                    &raw mut gtest_ar,
                    c"dispatcher.GetJobFor(shared_1, base::MutexGuard(&dispatcher.mutex_)) ->state".as_ptr(),
                    c"LazyCompileDispatcher::Job::State::kReadyToFinalize".as_ptr(),
                    &raw const (*LazyCompileDispatcher::GetJobFor(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared_1),
                        &rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex_)).0,
                    ))
                    .state,
                    &lazy_compile_dispatcher_job_state::kReadyToFinalize,
                );
                let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_37, Message);
                        rt::temp!(t_39, AssertHelper);
                        Message::ctor(t_37.p());
                        let a_38 = t_37.live() as *const Message;
                        AssertHelper::ctor(
                            t_39.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            509,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_39.live(), a_38);
                    }
                    return;
                }
            }
        } else {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_atomic_State_State(
                    &raw mut gtest_ar,
                    c"dispatcher.GetJobFor(shared_2, base::MutexGuard(&dispatcher.mutex_)) ->state".as_ptr(),
                    c"LazyCompileDispatcher::Job::State::kReadyToFinalize".as_ptr(),
                    &raw const (*LazyCompileDispatcher::GetJobFor(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared_2),
                        &rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex_)).0,
                    ))
                    .state,
                    &lazy_compile_dispatcher_job_state::kReadyToFinalize,
                );
                let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_40, Message);
                        rt::temp!(t_42, AssertHelper);
                        Message::ctor(t_40.p());
                        let a_41 = t_40.live() as *const Message;
                        AssertHelper::ctor(
                            t_42.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            514,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_42.live(), a_41);
                    }
                    return;
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_bool_bool(
                &raw mut gtest_ar,
                c"dispatcher.IsEnqueued(shared_1)".as_ptr(),
                c"dispatcher.IsEnqueued(shared_2)".as_ptr(),
                &LazyCompileDispatcher::IsEnqueued(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared_1),
                ),
                &LazyCompileDispatcher::IsEnqueued(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared_2),
                ),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        516,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_bool_bool(
                &raw mut gtest_ar,
                c"shared_1->is_compiled()".as_ptr(),
                c"shared_2->is_compiled()".as_ptr(),
                &SharedFunctionInfo::is_compiled(shared_1.internal_op_arrow_const_e867b().op_arrow()),
                &SharedFunctionInfo::is_compiled(shared_2.internal_op_arrow_const_e867b().op_arrow()),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        517,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::IdleTaskPending(platform)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_52, string);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_51.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        518,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_52.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_52.live()
                        }),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
                return;
            }
        }
        // Now grant a lot of idle time and freeze time.
        MockPlatform::RunIdleTask(platform, 1000.0, 0.0);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LazyCompileDispatcher::IsEnqueued(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared_1),
                )),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_56, string);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_55.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        523,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_56.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared_1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_56.live()
                        }),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LazyCompileDispatcher::IsEnqueued(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared_2),
                )),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_60, string);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_59.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        524,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_60.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared_2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_60.live()
                        }),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared_1.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_64, string);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_63.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        525,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_64.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_1->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_64.live()
                        }),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared_2.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_65, Message);
                    rt::temp!(t_68, string);
                    rt::temp!(t_67, AssertHelper);
                    Message::ctor(t_65.p());
                    let a_66 = t_65.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_67.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        526,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_68.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_2->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_68.live()
                        }),
                    );
                    AssertHelper::op_assign(t_67.live(), a_66);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::IdleTaskPending(platform)),
                expected_result: false,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_69, Message);
                    rt::temp!(t_72, string);
                    rt::temp!(t_71, AssertHelper);
                    Message::ctor(t_69.p());
                    let a_70 = t_69.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_71.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        527,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_72.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_72.live()
                        }),
                    );
                    AssertHelper::op_assign(t_71.live(), a_70);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::JobTaskPending(platform)),
                expected_result: false,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_73, Message);
                    rt::temp!(t_76, string);
                    rt::temp!(t_75, AssertHelper);
                    Message::ctor(t_73.p());
                    let a_74 = t_73.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_75.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        528,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_76.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.JobTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_76.live()
                        }),
                    );
                    AssertHelper::op_assign(t_75.live(), a_74);
                }
                return;
            }
        }
        LazyCompileDispatcher::AbortAll(dispatcher);
    }
}

pub static LazyCompileDispatcherTest_IdleTaskSmallIdleTime_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LazyCompileDispatcherTest_IdleTaskSmallIdleTime_Test_test_info_() {
    *LazyCompileDispatcherTest_IdleTaskSmallIdleTime_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_792f);
        string::ctor_0(t_1.p(), c"LazyCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IdleTaskSmallIdleTime".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    462,
                );
                t_2.live()
            },
            GetTypeId_LazyCompileDispatcherTest(),
            SuiteApiResolver::<LazyCompileDispatcherTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_0c6fd(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                462,
            ),
            SuiteApiResolver::<LazyCompileDispatcherTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6f5f0(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                462,
            ),
            unique_ptr_792f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LazyCompileDispatcherTest_IdleTaskSmallIdleTime_Test>>(
                    TestFactoryImpl::<LazyCompileDispatcherTest_IdleTaskSmallIdleTime_Test>::internal_new_805ab(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LazyCompileDispatcherTest_IdleTaskSmallIdleTime_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LazyCompileDispatcherTest::dtor(this as *mut LazyCompileDispatcherTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest_IdleTaskException_Test {
    pub base: LazyCompileDispatcherTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest_IdleTaskException_Test_vtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTest_IdleTaskException_Test),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTest_IdleTaskException_Test),
    pub SetUp: unsafe fn(*mut LazyCompileDispatcherTest_IdleTaskException_Test),
    pub TearDown: unsafe fn(*mut LazyCompileDispatcherTest_IdleTaskException_Test),
    pub TestBody: unsafe fn(*mut LazyCompileDispatcherTest_IdleTaskException_Test),
    pub Setup:
        unsafe fn(*mut LazyCompileDispatcherTest_IdleTaskException_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LazyCompileDispatcherTest_IdleTaskException_Test_VTABLE: rt::Const<(
    rt::VTable<LazyCompileDispatcherTest_IdleTaskException_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LazyCompileDispatcherTest_IdleTaskException_Test_vtable {
        destroy: LazyCompileDispatcherTest_IdleTaskException_Test::dtor,
        delete: |p0| unsafe {
            LazyCompileDispatcherTest_IdleTaskException_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LazyCompileDispatcherTest_IdleTaskException_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LazyCompileDispatcherTest_IdleTaskException_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LazyCompileDispatcherTest::ctor(this as *mut LazyCompileDispatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const LazyCompileDispatcherTest_IdleTaskException_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(platform, MockPlatform);
        MockPlatform::ctor(platform);
        let _platform = rt::guard(platform);
        rt::local!(dispatcher, LazyCompileDispatcher);
        LazyCompileDispatcher::ctor(
            dispatcher,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            platform as *mut Platform,
            50,
        );
        let _dispatcher = rt::guard(dispatcher);
        rt::local!(raw_script, string);
        string::ctor_0(raw_script, c"(x) { var a = ".as_ptr(), rt::zeroed!(allocator<i8>));
        let _raw_script = rt::guard(raw_script);
        for _ in 0..1000i32 {
            // Alternate + and - to avoid n-ary operation nodes.
            string::op_add_assign_i8_ptr(raw_script, c"'x' + 'x' - ".as_ptr());
        }
        string::op_add_assign_i8_ptr(raw_script, c" 'x'; };".as_ptr());
        let script = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()) as *mut ScriptResource,
            ScriptResource::new(
                string::__Cr_c_str_const_e0295(raw_script),
                rt::strlen(string::__Cr_c_str_const_e0295(raw_script)),
                JSParameterCount(1) as u16,
            ),
        );
        let shared = CreateSharedFunctionInfo(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            script,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        546,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        LazyCompileDispatcherTest::EnqueueUnoptimizedCompileJob(
            dispatcher,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            shared,
        );
        // Run compile steps and finalize.
        MockPlatform::RunJobTasksAndBlock(platform, V8::GetCurrentPlatform());
        MockPlatform::RunIdleTask(platform, 1000.0, 0.0);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LazyCompileDispatcher::IsEnqueued(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_9, string);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_8.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        554,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_9.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_9.live()
                        }),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, string);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        555,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Isolate::has_exception(WithIsolateScopeMixin::<
                    WithIsolateMixin_TestWithPlatform,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ))),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, string);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        556,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_isolate()->has_exception()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
                return;
            }
        }
        LazyCompileDispatcher::AbortAll(dispatcher);
    }
}

pub static LazyCompileDispatcherTest_IdleTaskException_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LazyCompileDispatcherTest_IdleTaskException_Test_test_info_() {
    *LazyCompileDispatcherTest_IdleTaskException_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e734);
        string::ctor_0(t_1.p(), c"LazyCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IdleTaskException".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    532,
                );
                t_2.live()
            },
            GetTypeId_LazyCompileDispatcherTest(),
            SuiteApiResolver::<LazyCompileDispatcherTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_0c6fd(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                532,
            ),
            SuiteApiResolver::<LazyCompileDispatcherTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6f5f0(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                532,
            ),
            unique_ptr_e734::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LazyCompileDispatcherTest_IdleTaskException_Test>>(
                    TestFactoryImpl::<LazyCompileDispatcherTest_IdleTaskException_Test>::internal_new_b56f7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LazyCompileDispatcherTest_IdleTaskException_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LazyCompileDispatcherTest::dtor(this as *mut LazyCompileDispatcherTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest_FinishNowWithWorkerTask_Test {
    pub base: LazyCompileDispatcherTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest_FinishNowWithWorkerTask_Test_vtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTest_FinishNowWithWorkerTask_Test),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTest_FinishNowWithWorkerTask_Test),
    pub SetUp: unsafe fn(*mut LazyCompileDispatcherTest_FinishNowWithWorkerTask_Test),
    pub TearDown: unsafe fn(*mut LazyCompileDispatcherTest_FinishNowWithWorkerTask_Test),
    pub TestBody: unsafe fn(*mut LazyCompileDispatcherTest_FinishNowWithWorkerTask_Test),
    pub Setup: unsafe fn(
        *mut LazyCompileDispatcherTest_FinishNowWithWorkerTask_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LazyCompileDispatcherTest_FinishNowWithWorkerTask_Test_VTABLE: rt::Const<(
    rt::VTable<LazyCompileDispatcherTest_FinishNowWithWorkerTask_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LazyCompileDispatcherTest_FinishNowWithWorkerTask_Test_vtable {
        destroy: LazyCompileDispatcherTest_FinishNowWithWorkerTask_Test::dtor,
        delete: |p0| unsafe {
            LazyCompileDispatcherTest_FinishNowWithWorkerTask_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LazyCompileDispatcherTest_FinishNowWithWorkerTask_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LazyCompileDispatcherTest_FinishNowWithWorkerTask_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LazyCompileDispatcherTest::ctor(this as *mut LazyCompileDispatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const LazyCompileDispatcherTest_FinishNowWithWorkerTask_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(platform, MockPlatform);
        MockPlatform::ctor(platform);
        let _platform = rt::guard(platform);
        rt::local!(dispatcher, LazyCompileDispatcher);
        LazyCompileDispatcher::ctor(
            dispatcher,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            platform as *mut Platform,
            (*v8_flags.p()).stack_size.to_i32() as usize,
        );
        let _dispatcher = rt::guard(dispatcher);
        let shared = CreateSharedFunctionInfo(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ScriptResource>(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
                )),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        566,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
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
        LazyCompileDispatcherTest::EnqueueUnoptimizedCompileJob(
            dispatcher,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            shared,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LazyCompileDispatcher::IsEnqueued(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        570,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
                )),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        571,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"dispatcher.pending_background_jobs_.size()".as_ptr(),
                c"1u".as_ptr(),
                &vector_Job_ptr::size(&raw const (*dispatcher).pending_background_jobs_),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        573,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"dispatcher.finalizable_jobs_.size()".as_ptr(),
                c"0u".as_ptr(),
                &vector_Job_ptr::size(&raw const (*dispatcher).finalizable_jobs_),
                &0,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        574,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_atomic_State_State(
                &raw mut gtest_ar,
                c"dispatcher.GetJobFor(shared, base::MutexGuard(&dispatcher.mutex_))->state".as_ptr(),
                c"LazyCompileDispatcher::Job::State::kReadyToFinalize".as_ptr(),
                &raw const (*LazyCompileDispatcher::GetJobFor(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
                    &rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex_)).0,
                ))
                .state,
                &lazy_compile_dispatcher_job_state::kReadyToFinalize,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        577,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::JobTaskPending(platform)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, string);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        578,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.JobTaskPending()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
                return;
            }
        }
        // This does not block, but races with the FinishNow() call below.
        MockPlatform::RunJobTasks(platform, V8::GetCurrentPlatform());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LazyCompileDispatcher::FinishNow(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_29, string);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_28.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        583,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_29.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.FinishNow(shared)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_29.live()
                        }),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
                return;
            }
        }
        // Finishing removes the SFI from the queue.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LazyCompileDispatcher::IsEnqueued(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
                )),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_33, string);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_32.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        585,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_33.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_33.live()
                        }),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_37, string);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_36.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        587,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_37.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_37.live()
                        }),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
                return;
            }
        }
        if MockPlatform::IdleTaskPending(platform) {
            MockPlatform::ClearIdleTask(platform);
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::JobTaskPending(platform)),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_41, string);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_40.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        589,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_41.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.JobTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_41.live()
                        }),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
                return;
            }
        }
        LazyCompileDispatcher::AbortAll(dispatcher);
    }
}

pub static LazyCompileDispatcherTest_FinishNowWithWorkerTask_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LazyCompileDispatcherTest_FinishNowWithWorkerTask_Test_test_info_() {
    *LazyCompileDispatcherTest_FinishNowWithWorkerTask_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2466);
        string::ctor_0(t_1.p(), c"LazyCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FinishNowWithWorkerTask".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    560,
                );
                t_2.live()
            },
            GetTypeId_LazyCompileDispatcherTest(),
            SuiteApiResolver::<LazyCompileDispatcherTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_0c6fd(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                560,
            ),
            SuiteApiResolver::<LazyCompileDispatcherTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6f5f0(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                560,
            ),
            unique_ptr_2466::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LazyCompileDispatcherTest_FinishNowWithWorkerTask_Test>>(
                    TestFactoryImpl::<LazyCompileDispatcherTest_FinishNowWithWorkerTask_Test>::internal_new_7732a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LazyCompileDispatcherTest_FinishNowWithWorkerTask_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LazyCompileDispatcherTest::dtor(this as *mut LazyCompileDispatcherTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest_IdleTaskMultipleJobs_Test {
    pub base: LazyCompileDispatcherTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest_IdleTaskMultipleJobs_Test_vtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTest_IdleTaskMultipleJobs_Test),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTest_IdleTaskMultipleJobs_Test),
    pub SetUp: unsafe fn(*mut LazyCompileDispatcherTest_IdleTaskMultipleJobs_Test),
    pub TearDown: unsafe fn(*mut LazyCompileDispatcherTest_IdleTaskMultipleJobs_Test),
    pub TestBody: unsafe fn(*mut LazyCompileDispatcherTest_IdleTaskMultipleJobs_Test),
    pub Setup:
        unsafe fn(*mut LazyCompileDispatcherTest_IdleTaskMultipleJobs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LazyCompileDispatcherTest_IdleTaskMultipleJobs_Test_VTABLE: rt::Const<(
    rt::VTable<LazyCompileDispatcherTest_IdleTaskMultipleJobs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LazyCompileDispatcherTest_IdleTaskMultipleJobs_Test_vtable {
        destroy: LazyCompileDispatcherTest_IdleTaskMultipleJobs_Test::dtor,
        delete: |p0| unsafe {
            LazyCompileDispatcherTest_IdleTaskMultipleJobs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LazyCompileDispatcherTest_IdleTaskMultipleJobs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LazyCompileDispatcherTest_IdleTaskMultipleJobs_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LazyCompileDispatcherTest::ctor(this as *mut LazyCompileDispatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const LazyCompileDispatcherTest_IdleTaskMultipleJobs_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(platform, MockPlatform);
        MockPlatform::ctor(platform);
        let _platform = rt::guard(platform);
        rt::local!(dispatcher, LazyCompileDispatcher);
        LazyCompileDispatcher::ctor(
            dispatcher,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            platform as *mut Platform,
            (*v8_flags.p()).stack_size.to_i32() as usize,
        );
        let _dispatcher = rt::guard(dispatcher);
        let shared_1 = CreateSharedFunctionInfo(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ScriptResource>(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared_1.internal_op_arrow_const_e867b().op_arrow(),
                )),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        599,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_1->is_compiled()".as_ptr(),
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
        let shared_2 = CreateSharedFunctionInfo(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ScriptResource>(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared_2.internal_op_arrow_const_e867b().op_arrow(),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        602,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_2->is_compiled()".as_ptr(),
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
        LazyCompileDispatcherTest::EnqueueUnoptimizedCompileJob(
            dispatcher,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            shared_1,
        );
        LazyCompileDispatcherTest::EnqueueUnoptimizedCompileJob(
            dispatcher,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            shared_2,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LazyCompileDispatcher::IsEnqueued(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared_1),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        607,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared_1)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LazyCompileDispatcher::IsEnqueued(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared_2),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        608,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared_2)".as_ptr(),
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
        // Run compile steps and finalize.
        MockPlatform::RunJobTasksAndBlock(platform, V8::GetCurrentPlatform());
        MockPlatform::RunIdleTask(platform, 1000.0, 0.0);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LazyCompileDispatcher::IsEnqueued(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared_1),
                )),
                expected_result: false,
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        614,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared_1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LazyCompileDispatcher::IsEnqueued(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared_2),
                )),
                expected_result: false,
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        615,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared_2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared_1.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: true,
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        616,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_1->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared_2.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        617,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_2->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::IdleTaskPending(platform)),
                expected_result: false,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, string);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        618,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::JobTaskPending(platform)),
                expected_result: false,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, string);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        619,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.JobTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
                return;
            }
        }
        LazyCompileDispatcher::AbortAll(dispatcher);
    }
}

pub static LazyCompileDispatcherTest_IdleTaskMultipleJobs_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LazyCompileDispatcherTest_IdleTaskMultipleJobs_Test_test_info_() {
    *LazyCompileDispatcherTest_IdleTaskMultipleJobs_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a7ef);
        string::ctor_0(t_1.p(), c"LazyCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IdleTaskMultipleJobs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    593,
                );
                t_2.live()
            },
            GetTypeId_LazyCompileDispatcherTest(),
            SuiteApiResolver::<LazyCompileDispatcherTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_0c6fd(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                593,
            ),
            SuiteApiResolver::<LazyCompileDispatcherTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6f5f0(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                593,
            ),
            unique_ptr_a7ef::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LazyCompileDispatcherTest_IdleTaskMultipleJobs_Test>>(
                    TestFactoryImpl::<LazyCompileDispatcherTest_IdleTaskMultipleJobs_Test>::internal_new_aa16d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LazyCompileDispatcherTest_IdleTaskMultipleJobs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LazyCompileDispatcherTest::dtor(this as *mut LazyCompileDispatcherTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest_FinishNowException_Test {
    pub base: LazyCompileDispatcherTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest_FinishNowException_Test_vtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTest_FinishNowException_Test),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTest_FinishNowException_Test),
    pub SetUp: unsafe fn(*mut LazyCompileDispatcherTest_FinishNowException_Test),
    pub TearDown: unsafe fn(*mut LazyCompileDispatcherTest_FinishNowException_Test),
    pub TestBody: unsafe fn(*mut LazyCompileDispatcherTest_FinishNowException_Test),
    pub Setup:
        unsafe fn(*mut LazyCompileDispatcherTest_FinishNowException_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LazyCompileDispatcherTest_FinishNowException_Test_VTABLE: rt::Const<(
    rt::VTable<LazyCompileDispatcherTest_FinishNowException_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LazyCompileDispatcherTest_FinishNowException_Test_vtable {
        destroy: LazyCompileDispatcherTest_FinishNowException_Test::dtor,
        delete: |p0| unsafe {
            LazyCompileDispatcherTest_FinishNowException_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LazyCompileDispatcherTest_FinishNowException_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LazyCompileDispatcherTest_FinishNowException_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LazyCompileDispatcherTest::ctor(this as *mut LazyCompileDispatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const LazyCompileDispatcherTest_FinishNowException_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(platform, MockPlatform);
        MockPlatform::ctor(platform);
        let _platform = rt::guard(platform);
        rt::local!(dispatcher, LazyCompileDispatcher);
        LazyCompileDispatcher::ctor(
            dispatcher,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            platform as *mut Platform,
            50,
        );
        let _dispatcher = rt::guard(dispatcher);
        rt::local!(raw_script, string);
        string::ctor_0(raw_script, c"(x) { var a = ".as_ptr(), rt::zeroed!(allocator<i8>));
        let _raw_script = rt::guard(raw_script);
        for _ in 0..1000i32 {
            // Alternate + and - to avoid n-ary operation nodes.
            string::op_add_assign_i8_ptr(raw_script, c"'x' + 'x' - ".as_ptr());
        }
        string::op_add_assign_i8_ptr(raw_script, c" 'x'; };".as_ptr());
        let script = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()) as *mut ScriptResource,
            ScriptResource::new(
                string::__Cr_c_str_const_e0295(raw_script),
                rt::strlen(string::__Cr_c_str_const_e0295(raw_script)),
                JSParameterCount(1) as u16,
            ),
        );
        let shared = CreateSharedFunctionInfo(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            script,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        637,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        LazyCompileDispatcherTest::EnqueueUnoptimizedCompileJob(
            dispatcher,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            shared,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LazyCompileDispatcher::FinishNow(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_9, string);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_8.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        641,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_9.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.FinishNow(shared)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_9.live()
                        }),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LazyCompileDispatcher::IsEnqueued(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, string);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        643,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, string);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        644,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Isolate::has_exception(WithIsolateScopeMixin::<
                    WithIsolateMixin_TestWithPlatform,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ))),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_21, string);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_20.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        645,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_21.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_isolate()->has_exception()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_21.live()
                        }),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
                return;
            }
        }
        Isolate::clear_exception(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::IdleTaskPending(platform)),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, string);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        648,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
                return;
            }
        }
        LazyCompileDispatcher::AbortAll(dispatcher);
    }
}

pub static LazyCompileDispatcherTest_FinishNowException_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LazyCompileDispatcherTest_FinishNowException_Test_test_info_() {
    *LazyCompileDispatcherTest_FinishNowException_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ffdd);
        string::ctor_0(t_1.p(), c"LazyCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FinishNowException".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    623,
                );
                t_2.live()
            },
            GetTypeId_LazyCompileDispatcherTest(),
            SuiteApiResolver::<LazyCompileDispatcherTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_0c6fd(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                623,
            ),
            SuiteApiResolver::<LazyCompileDispatcherTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6f5f0(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                623,
            ),
            unique_ptr_ffdd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LazyCompileDispatcherTest_FinishNowException_Test>>(
                    TestFactoryImpl::<LazyCompileDispatcherTest_FinishNowException_Test>::internal_new_99104(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LazyCompileDispatcherTest_FinishNowException_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LazyCompileDispatcherTest::dtor(this as *mut LazyCompileDispatcherTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest_AbortJobNotStarted_Test {
    pub base: LazyCompileDispatcherTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest_AbortJobNotStarted_Test_vtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTest_AbortJobNotStarted_Test),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTest_AbortJobNotStarted_Test),
    pub SetUp: unsafe fn(*mut LazyCompileDispatcherTest_AbortJobNotStarted_Test),
    pub TearDown: unsafe fn(*mut LazyCompileDispatcherTest_AbortJobNotStarted_Test),
    pub TestBody: unsafe fn(*mut LazyCompileDispatcherTest_AbortJobNotStarted_Test),
    pub Setup:
        unsafe fn(*mut LazyCompileDispatcherTest_AbortJobNotStarted_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LazyCompileDispatcherTest_AbortJobNotStarted_Test_VTABLE: rt::Const<(
    rt::VTable<LazyCompileDispatcherTest_AbortJobNotStarted_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LazyCompileDispatcherTest_AbortJobNotStarted_Test_vtable {
        destroy: LazyCompileDispatcherTest_AbortJobNotStarted_Test::dtor,
        delete: |p0| unsafe {
            LazyCompileDispatcherTest_AbortJobNotStarted_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LazyCompileDispatcherTest_AbortJobNotStarted_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LazyCompileDispatcherTest_AbortJobNotStarted_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LazyCompileDispatcherTest::ctor(this as *mut LazyCompileDispatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const LazyCompileDispatcherTest_AbortJobNotStarted_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(platform, MockPlatform);
        MockPlatform::ctor(platform);
        let _platform = rt::guard(platform);
        rt::local!(dispatcher, LazyCompileDispatcher);
        LazyCompileDispatcher::ctor(
            dispatcher,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            platform as *mut Platform,
            (*v8_flags.p()).stack_size.to_i32() as usize,
        );
        let _dispatcher = rt::guard(dispatcher);
        let shared = CreateSharedFunctionInfo(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ScriptResource>(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
                )),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        658,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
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
        LazyCompileDispatcherTest::EnqueueUnoptimizedCompileJob(
            dispatcher,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            shared,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        662,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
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
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"dispatcher.pending_background_jobs_.size()".as_ptr(),
                c"1u".as_ptr(),
                &vector_Job_ptr::size(&raw const (*dispatcher).pending_background_jobs_),
                &1,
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
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        664,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"dispatcher.finalizable_jobs_.size()".as_ptr(),
                c"0u".as_ptr(),
                &vector_Job_ptr::size(&raw const (*dispatcher).finalizable_jobs_),
                &0,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        665,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_atomic_State_State(
                &raw mut gtest_ar,
                c"dispatcher.GetJobFor(shared, base::MutexGuard(&dispatcher.mutex_))->state".as_ptr(),
                c"LazyCompileDispatcher::Job::State::kReadyToFinalize".as_ptr(),
                &raw const (*LazyCompileDispatcher::GetJobFor(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
                    &rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex_)).0,
                ))
                .state,
                &lazy_compile_dispatcher_job_state::kReadyToFinalize,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        668,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::JobTaskPending(platform)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_21, string);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_20.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        669,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_21.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.JobTaskPending()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_21.live()
                        }),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
                return;
            }
        }
        LazyCompileDispatcher::AbortJob(
            dispatcher,
            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
        );
        // Aborting removes the job from the queue.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, string);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        674,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::IdleTaskPending(platform)),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_29, string);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_28.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        675,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_29.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_29.live()
                        }),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
                return;
            }
        }
        LazyCompileDispatcher::AbortAll(dispatcher);
    }
}

pub static LazyCompileDispatcherTest_AbortJobNotStarted_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LazyCompileDispatcherTest_AbortJobNotStarted_Test_test_info_() {
    *LazyCompileDispatcherTest_AbortJobNotStarted_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_0c88_ba6eb99c4bf50c88);
        string::ctor_0(t_1.p(), c"LazyCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AbortJobNotStarted".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    652,
                );
                t_2.live()
            },
            GetTypeId_LazyCompileDispatcherTest(),
            SuiteApiResolver::<LazyCompileDispatcherTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_0c6fd(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                652,
            ),
            SuiteApiResolver::<LazyCompileDispatcherTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6f5f0(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                652,
            ),
            __Cr_unique_ptr_0c88_ba6eb99c4bf50c88::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LazyCompileDispatcherTest_AbortJobNotStarted_Test>>(
                    TestFactoryImpl::<LazyCompileDispatcherTest_AbortJobNotStarted_Test>::internal_new_df919(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LazyCompileDispatcherTest_AbortJobNotStarted_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LazyCompileDispatcherTest::dtor(this as *mut LazyCompileDispatcherTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest_AbortJobAlreadyStarted_Test {
    pub base: LazyCompileDispatcherTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest_AbortJobAlreadyStarted_Test_vtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTest_AbortJobAlreadyStarted_Test),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTest_AbortJobAlreadyStarted_Test),
    pub SetUp: unsafe fn(*mut LazyCompileDispatcherTest_AbortJobAlreadyStarted_Test),
    pub TearDown: unsafe fn(*mut LazyCompileDispatcherTest_AbortJobAlreadyStarted_Test),
    pub TestBody: unsafe fn(*mut LazyCompileDispatcherTest_AbortJobAlreadyStarted_Test),
    pub Setup: unsafe fn(
        *mut LazyCompileDispatcherTest_AbortJobAlreadyStarted_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LazyCompileDispatcherTest_AbortJobAlreadyStarted_Test_VTABLE: rt::Const<(
    rt::VTable<LazyCompileDispatcherTest_AbortJobAlreadyStarted_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LazyCompileDispatcherTest_AbortJobAlreadyStarted_Test_vtable {
        destroy: LazyCompileDispatcherTest_AbortJobAlreadyStarted_Test::dtor,
        delete: |p0| unsafe {
            LazyCompileDispatcherTest_AbortJobAlreadyStarted_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LazyCompileDispatcherTest_AbortJobAlreadyStarted_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LazyCompileDispatcherTest_AbortJobAlreadyStarted_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LazyCompileDispatcherTest::ctor(this as *mut LazyCompileDispatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const LazyCompileDispatcherTest_AbortJobAlreadyStarted_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(platform, MockPlatform);
        MockPlatform::ctor(platform);
        let _platform = rt::guard(platform);
        rt::local!(dispatcher, LazyCompileDispatcher);
        LazyCompileDispatcher::ctor(
            dispatcher,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            platform as *mut Platform,
            (*v8_flags.p()).stack_size.to_i32() as usize,
        );
        let _dispatcher = rt::guard(dispatcher);
        let shared = CreateSharedFunctionInfo(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ScriptResource>(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
                )),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        685,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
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
        LazyCompileDispatcherTest::EnqueueUnoptimizedCompileJob(
            dispatcher,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            shared,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        689,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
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
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"dispatcher.pending_background_jobs_.size()".as_ptr(),
                c"1u".as_ptr(),
                &vector_Job_ptr::size(&raw const (*dispatcher).pending_background_jobs_),
                &1,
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
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        691,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"dispatcher.finalizable_jobs_.size()".as_ptr(),
                c"0u".as_ptr(),
                &vector_Job_ptr::size(&raw const (*dispatcher).finalizable_jobs_),
                &0,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        692,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_atomic_State_State(
                &raw mut gtest_ar,
                c"dispatcher.GetJobFor(shared, base::MutexGuard(&dispatcher.mutex_))->state".as_ptr(),
                c"LazyCompileDispatcher::Job::State::kReadyToFinalize".as_ptr(),
                &raw const (*LazyCompileDispatcher::GetJobFor(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
                    &rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex_)).0,
                ))
                .state,
                &lazy_compile_dispatcher_job_state::kReadyToFinalize,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        695,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::JobTaskPending(platform)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_21, string);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_20.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        696,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_21.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.JobTaskPending()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_21.live()
                        }),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
                return;
            }
        }
        // Have dispatcher block on the background thread when running the job.
        {
            let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex_));
            AtomicValue::<bool>::SetValue_bool(&raw mut (*dispatcher).block_for_testing_, true);
        }
        // Start background thread and wait until it is about to run the job.
        MockPlatform::RunJobTasks(platform, V8::GetCurrentPlatform());
        while AtomicValue::<bool>::base_Value_const_7b11a(&raw const (*dispatcher).block_for_testing_) {}
        // Now abort while dispatcher is in the middle of running the job.
        LazyCompileDispatcher::AbortJob(
            dispatcher,
            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
        );
        // Unblock background thread, and wait for job to complete.
        {
            let _lock_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex_));
            Semaphore::Signal(&raw mut (*dispatcher).semaphore_for_testing_);
        }
        MockPlatform::BlockUntilComplete(platform);
        // Job should have finished running and then been aborted.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, string);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        720,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"dispatcher.pending_background_jobs_.size()".as_ptr(),
                c"0u".as_ptr(),
                &vector_Job_ptr::size(&raw const (*dispatcher).pending_background_jobs_),
                &0,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        722,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"dispatcher.finalizable_jobs_.size()".as_ptr(),
                c"1u".as_ptr(),
                &vector_Job_ptr::size(&raw const (*dispatcher).finalizable_jobs_),
                &1,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor(
                        t_31.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        723,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_atomic_State_State(
                &raw mut gtest_ar,
                c"dispatcher.GetJobFor(shared, base::MutexGuard(&dispatcher.mutex_))->state".as_ptr(),
                c"LazyCompileDispatcher::Job::State::kAborted".as_ptr(),
                &raw const (*LazyCompileDispatcher::GetJobFor(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
                    &rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex_)).0,
                ))
                .state,
                &lazy_compile_dispatcher_job_state::kAborted,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_32, Message);
                    rt::temp!(t_34, AssertHelper);
                    Message::ctor(t_32.p());
                    let a_33 = t_32.live() as *const Message;
                    AssertHelper::ctor(
                        t_34.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        726,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_34.live(), a_33);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::JobTaskPending(platform)),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_35, Message);
                    rt::temp!(t_38, string);
                    rt::temp!(t_37, AssertHelper);
                    Message::ctor(t_35.p());
                    let a_36 = t_35.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_37.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        727,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_38.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.JobTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_38.live()
                        }),
                    );
                    AssertHelper::op_assign(t_37.live(), a_36);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::IdleTaskPending(platform)),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_39, Message);
                    rt::temp!(t_42, string);
                    rt::temp!(t_41, AssertHelper);
                    Message::ctor(t_39.p());
                    let a_40 = t_39.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_41.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        728,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_42.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_42.live()
                        }),
                    );
                    AssertHelper::op_assign(t_41.live(), a_40);
                }
                return;
            }
        }
        // Runt the pending idle task
        MockPlatform::RunIdleTask(platform, 1000.0, 0.0);
        // Aborting removes the SFI from the queue.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: false,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_46, string);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_45.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        734,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_46.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_46.live()
                        }),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::IdleTaskPending(platform)),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_47, Message);
                    rt::temp!(t_50, string);
                    rt::temp!(t_49, AssertHelper);
                    Message::ctor(t_47.p());
                    let a_48 = t_47.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_49.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        735,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_50.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_50.live()
                        }),
                    );
                    AssertHelper::op_assign(t_49.live(), a_48);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::JobTaskPending(platform)),
                expected_result: false,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_51, Message);
                    rt::temp!(t_54, string);
                    rt::temp!(t_53, AssertHelper);
                    Message::ctor(t_51.p());
                    let a_52 = t_51.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_53.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        736,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_54.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.JobTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_54.live()
                        }),
                    );
                    AssertHelper::op_assign(t_53.live(), a_52);
                }
                return;
            }
        }
        LazyCompileDispatcher::AbortAll(dispatcher);
    }
}

pub static LazyCompileDispatcherTest_AbortJobAlreadyStarted_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LazyCompileDispatcherTest_AbortJobAlreadyStarted_Test_test_info_() {
    *LazyCompileDispatcherTest_AbortJobAlreadyStarted_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_985c);
        string::ctor_0(t_1.p(), c"LazyCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AbortJobAlreadyStarted".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    679,
                );
                t_2.live()
            },
            GetTypeId_LazyCompileDispatcherTest(),
            SuiteApiResolver::<LazyCompileDispatcherTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_0c6fd(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                679,
            ),
            SuiteApiResolver::<LazyCompileDispatcherTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6f5f0(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                679,
            ),
            unique_ptr_985c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LazyCompileDispatcherTest_AbortJobAlreadyStarted_Test>>(
                    TestFactoryImpl::<LazyCompileDispatcherTest_AbortJobAlreadyStarted_Test>::internal_new_b4221(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LazyCompileDispatcherTest_AbortJobAlreadyStarted_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LazyCompileDispatcherTest::dtor(this as *mut LazyCompileDispatcherTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest_CompileLazyFinishesDispatcherJob_Test {
    pub base: LazyCompileDispatcherTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest_CompileLazyFinishesDispatcherJob_Test_vtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTest_CompileLazyFinishesDispatcherJob_Test),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTest_CompileLazyFinishesDispatcherJob_Test),
    pub SetUp: unsafe fn(*mut LazyCompileDispatcherTest_CompileLazyFinishesDispatcherJob_Test),
    pub TearDown: unsafe fn(*mut LazyCompileDispatcherTest_CompileLazyFinishesDispatcherJob_Test),
    pub TestBody: unsafe fn(*mut LazyCompileDispatcherTest_CompileLazyFinishesDispatcherJob_Test),
    pub Setup: unsafe fn(
        *mut LazyCompileDispatcherTest_CompileLazyFinishesDispatcherJob_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LazyCompileDispatcherTest_CompileLazyFinishesDispatcherJob_Test_VTABLE: rt::Const<(
    rt::VTable<LazyCompileDispatcherTest_CompileLazyFinishesDispatcherJob_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LazyCompileDispatcherTest_CompileLazyFinishesDispatcherJob_Test_vtable {
        destroy: LazyCompileDispatcherTest_CompileLazyFinishesDispatcherJob_Test::dtor,
        delete: |p0| unsafe {
            LazyCompileDispatcherTest_CompileLazyFinishesDispatcherJob_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LazyCompileDispatcherTest_CompileLazyFinishesDispatcherJob_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LazyCompileDispatcherTest_CompileLazyFinishesDispatcherJob_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LazyCompileDispatcherTest::ctor(this as *mut LazyCompileDispatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const LazyCompileDispatcherTest_CompileLazyFinishesDispatcherJob_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Use the real dispatcher so that CompileLazy checks the same one for
        // enqueued functions.
        let dispatcher =
            Isolate::lazy_compile_dispatcher(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
        let script = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()) as *mut ScriptResource,
            ScriptResource::new(
                LazyCompileDispatcherTest_CompileLazyFinishesDispatcherJob_Test_TestBody_raw_script.p() as *const i8,
                37,
                JSParameterCount(0) as u16,
            ),
        );
        let f = TestWithNativeContext::RunJS_JSFunction(
            this as *mut TestWithNativeContext,
            script as *mut String__ExternalOneByteStringResource,
        );
        let shared = Handle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::shared(f.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        750,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        LazyCompileDispatcherTest::EnqueueUnoptimizedCompileJob(
            dispatcher,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            shared,
        );
        // Now force the function to run and ensure CompileLazy finished and dequeues
        // it from the dispatcher.
        TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
            this as *mut TestWithNativeContext,
            c"lazy();".as_ptr(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_9, string);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_8.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        757,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_9.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_9.live()
                        }),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LazyCompileDispatcher::IsEnqueued(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, string);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        758,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher->IsEnqueued(shared)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
                return;
            }
        }
    }
}

pub static LazyCompileDispatcherTest_CompileLazyFinishesDispatcherJob_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LazyCompileDispatcherTest_CompileLazyFinishesDispatcherJob_Test_test_info_() {
    *LazyCompileDispatcherTest_CompileLazyFinishesDispatcherJob_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_53af);
        string::ctor_0(t_1.p(), c"LazyCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompileLazyFinishesDispatcherJob".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    740,
                );
                t_2.live()
            },
            GetTypeId_LazyCompileDispatcherTest(),
            SuiteApiResolver::<LazyCompileDispatcherTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_0c6fd(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                740,
            ),
            SuiteApiResolver::<LazyCompileDispatcherTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6f5f0(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                740,
            ),
            unique_ptr_53af::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LazyCompileDispatcherTest_CompileLazyFinishesDispatcherJob_Test>,
                >(TestFactoryImpl::<
                    LazyCompileDispatcherTest_CompileLazyFinishesDispatcherJob_Test,
                >::internal_new_c76f5());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LazyCompileDispatcherTest_CompileLazyFinishesDispatcherJob_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LazyCompileDispatcherTest::dtor(this as *mut LazyCompileDispatcherTest); }
}

pub static LazyCompileDispatcherTest_CompileLazyFinishesDispatcherJob_Test_TestBody_raw_script: rt::Const<[i8; 38]> =
    rt::Const::new(rt::chars(b"function lazy() { return 42; }; lazy;"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest_CompileLazy2FinishesDispatcherJob_Test {
    pub base: LazyCompileDispatcherTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest_CompileLazy2FinishesDispatcherJob_Test_vtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTest_CompileLazy2FinishesDispatcherJob_Test),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTest_CompileLazy2FinishesDispatcherJob_Test),
    pub SetUp: unsafe fn(*mut LazyCompileDispatcherTest_CompileLazy2FinishesDispatcherJob_Test),
    pub TearDown: unsafe fn(*mut LazyCompileDispatcherTest_CompileLazy2FinishesDispatcherJob_Test),
    pub TestBody: unsafe fn(*mut LazyCompileDispatcherTest_CompileLazy2FinishesDispatcherJob_Test),
    pub Setup: unsafe fn(
        *mut LazyCompileDispatcherTest_CompileLazy2FinishesDispatcherJob_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LazyCompileDispatcherTest_CompileLazy2FinishesDispatcherJob_Test_VTABLE: rt::Const<(
    rt::VTable<LazyCompileDispatcherTest_CompileLazy2FinishesDispatcherJob_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LazyCompileDispatcherTest_CompileLazy2FinishesDispatcherJob_Test_vtable {
        destroy: LazyCompileDispatcherTest_CompileLazy2FinishesDispatcherJob_Test::dtor,
        delete: |p0| unsafe {
            LazyCompileDispatcherTest_CompileLazy2FinishesDispatcherJob_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LazyCompileDispatcherTest_CompileLazy2FinishesDispatcherJob_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LazyCompileDispatcherTest_CompileLazy2FinishesDispatcherJob_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LazyCompileDispatcherTest::ctor(this as *mut LazyCompileDispatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const LazyCompileDispatcherTest_CompileLazy2FinishesDispatcherJob_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Use the real dispatcher so that CompileLazy checks the same one for
        // enqueued functions.
        let dispatcher =
            Isolate::lazy_compile_dispatcher(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
        let source_2 = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()) as *mut ScriptResource,
            ScriptResource::new(
                LazyCompileDispatcherTest_CompileLazy2FinishesDispatcherJob_Test_TestBody_raw_source_2.p() as *const i8,
                39,
                JSParameterCount(0) as u16,
            ),
        );
        let lazy2 = TestWithNativeContext::RunJS_JSFunction(
            this as *mut TestWithNativeContext,
            source_2 as *mut String__ExternalOneByteStringResource,
        );
        let shared_2 = Handle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::shared(lazy2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared_2.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        771,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_2->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        let source_1 = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()) as *mut ScriptResource,
            ScriptResource::new(
                LazyCompileDispatcherTest_CompileLazy2FinishesDispatcherJob_Test_TestBody_raw_source_1.p() as *const i8,
                44,
                JSParameterCount(0) as u16,
            ),
        );
        let lazy1 = TestWithNativeContext::RunJS_JSFunction(
            this as *mut TestWithNativeContext,
            source_1 as *mut String__ExternalOneByteStringResource,
        );
        let shared_1 = Handle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::shared(lazy1.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared_1.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, string);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        778,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_1->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        LazyCompileDispatcherTest::EnqueueUnoptimizedCompileJob(
            dispatcher,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            shared_1,
        );
        LazyCompileDispatcherTest::EnqueueUnoptimizedCompileJob(
            dispatcher,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            shared_2,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LazyCompileDispatcher::IsEnqueued(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared_1),
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        783,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher->IsEnqueued(shared_1)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LazyCompileDispatcher::IsEnqueued(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared_2),
                )),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        784,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher->IsEnqueued(shared_2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
                return;
            }
        }
        TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
            this as *mut TestWithNativeContext,
            c"lazy1();".as_ptr(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared_1.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_22, string);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_21.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        787,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_22.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_1->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_22.live()
                        }),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared_2.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_26, string);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_25.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        788,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_26.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_2->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_26.live()
                        }),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LazyCompileDispatcher::IsEnqueued(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared_1),
                )),
                expected_result: false,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_30, string);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_29.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        789,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_30.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher->IsEnqueued(shared_1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_30.live()
                        }),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LazyCompileDispatcher::IsEnqueued(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared_2),
                )),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_34, string);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_33.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        790,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_34.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher->IsEnqueued(shared_2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_34.live()
                        }),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
                return;
            }
        }
    }
}

pub static LazyCompileDispatcherTest_CompileLazy2FinishesDispatcherJob_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LazyCompileDispatcherTest_CompileLazy2FinishesDispatcherJob_Test_test_info_() {
    *LazyCompileDispatcherTest_CompileLazy2FinishesDispatcherJob_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bcc6);
        string::ctor_0(t_1.p(), c"LazyCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompileLazy2FinishesDispatcherJob".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    761,
                );
                t_2.live()
            },
            GetTypeId_LazyCompileDispatcherTest(),
            SuiteApiResolver::<LazyCompileDispatcherTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_0c6fd(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                761,
            ),
            SuiteApiResolver::<LazyCompileDispatcherTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6f5f0(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                761,
            ),
            unique_ptr_bcc6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LazyCompileDispatcherTest_CompileLazy2FinishesDispatcherJob_Test>,
                >(TestFactoryImpl::<
                    LazyCompileDispatcherTest_CompileLazy2FinishesDispatcherJob_Test,
                >::internal_new_5db42());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LazyCompileDispatcherTest_CompileLazy2FinishesDispatcherJob_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LazyCompileDispatcherTest::dtor(this as *mut LazyCompileDispatcherTest); }
}

pub static LazyCompileDispatcherTest_CompileLazy2FinishesDispatcherJob_Test_TestBody_raw_source_2: rt::Const<[i8; 40]> =
    rt::Const::new(rt::chars(b"function lazy2() { return 42; }; lazy2;"));

pub static LazyCompileDispatcherTest_CompileLazy2FinishesDispatcherJob_Test_TestBody_raw_source_1: rt::Const<[i8; 45]> =
    rt::Const::new(rt::chars(b"function lazy1() { return lazy2(); }; lazy1;"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest_CompileMultipleOnBackgroundThread_Test {
    pub base: LazyCompileDispatcherTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest_CompileMultipleOnBackgroundThread_Test_vtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTest_CompileMultipleOnBackgroundThread_Test),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTest_CompileMultipleOnBackgroundThread_Test),
    pub SetUp: unsafe fn(*mut LazyCompileDispatcherTest_CompileMultipleOnBackgroundThread_Test),
    pub TearDown: unsafe fn(*mut LazyCompileDispatcherTest_CompileMultipleOnBackgroundThread_Test),
    pub TestBody: unsafe fn(*mut LazyCompileDispatcherTest_CompileMultipleOnBackgroundThread_Test),
    pub Setup: unsafe fn(
        *mut LazyCompileDispatcherTest_CompileMultipleOnBackgroundThread_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LazyCompileDispatcherTest_CompileMultipleOnBackgroundThread_Test_VTABLE: rt::Const<(
    rt::VTable<LazyCompileDispatcherTest_CompileMultipleOnBackgroundThread_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LazyCompileDispatcherTest_CompileMultipleOnBackgroundThread_Test_vtable {
        destroy: LazyCompileDispatcherTest_CompileMultipleOnBackgroundThread_Test::dtor,
        delete: |p0| unsafe {
            LazyCompileDispatcherTest_CompileMultipleOnBackgroundThread_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LazyCompileDispatcherTest_CompileMultipleOnBackgroundThread_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LazyCompileDispatcherTest_CompileMultipleOnBackgroundThread_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LazyCompileDispatcherTest::ctor(this as *mut LazyCompileDispatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const LazyCompileDispatcherTest_CompileMultipleOnBackgroundThread_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(platform, MockPlatform);
        MockPlatform::ctor(platform);
        let _platform = rt::guard(platform);
        rt::local!(dispatcher, LazyCompileDispatcher);
        LazyCompileDispatcher::ctor(
            dispatcher,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            platform as *mut Platform,
            (*v8_flags.p()).stack_size.to_i32() as usize,
        );
        let _dispatcher = rt::guard(dispatcher);
        let shared_1 = CreateSharedFunctionInfo(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ScriptResource>(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared_1.internal_op_arrow_const_e867b().op_arrow(),
                )),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        799,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_1->is_compiled()".as_ptr(),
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
        let shared_2 = CreateSharedFunctionInfo(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ScriptResource>(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared_2.internal_op_arrow_const_e867b().op_arrow(),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        803,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_2->is_compiled()".as_ptr(),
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
        LazyCompileDispatcherTest::EnqueueUnoptimizedCompileJob(
            dispatcher,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            shared_1,
        );
        LazyCompileDispatcherTest::EnqueueUnoptimizedCompileJob(
            dispatcher,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            shared_2,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"dispatcher.pending_background_jobs_.size()".as_ptr(),
                c"2u".as_ptr(),
                &vector_Job_ptr::size(&raw const (*dispatcher).pending_background_jobs_),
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
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        810,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"dispatcher.finalizable_jobs_.size()".as_ptr(),
                c"0u".as_ptr(),
                &vector_Job_ptr::size(&raw const (*dispatcher).finalizable_jobs_),
                &0,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        811,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_atomic_State_State(
                &raw mut gtest_ar,
                c"dispatcher.GetJobFor(shared_1, base::MutexGuard(&dispatcher.mutex_)) ->state".as_ptr(),
                c"LazyCompileDispatcher::Job::State::kReadyToFinalize".as_ptr(),
                &raw const (*LazyCompileDispatcher::GetJobFor(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared_1),
                    &rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex_)).0,
                ))
                .state,
                &lazy_compile_dispatcher_job_state::kReadyToFinalize,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        815,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_atomic_State_State(
                &raw mut gtest_ar,
                c"dispatcher.GetJobFor(shared_2, base::MutexGuard(&dispatcher.mutex_)) ->state".as_ptr(),
                c"LazyCompileDispatcher::Job::State::kReadyToFinalize".as_ptr(),
                &raw const (*LazyCompileDispatcher::GetJobFor(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared_2),
                    &rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex_)).0,
                ))
                .state,
                &lazy_compile_dispatcher_job_state::kReadyToFinalize,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        819,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LazyCompileDispatcher::IsEnqueued(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared_1),
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        821,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared_1)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LazyCompileDispatcher::IsEnqueued(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared_2),
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        822,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared_2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared_1.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        823,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_1->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared_2.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, string);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        824,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_2->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::IdleTaskPending(platform)),
                expected_result: false,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, string);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        825,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::JobTaskPending(platform)),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_44, string);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_43.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        826,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.JobTaskPending()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_44.live()
                        }),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
                return;
            }
        }
        MockPlatform::RunJobTasksAndBlock(platform, V8::GetCurrentPlatform());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::IdleTaskPending(platform)),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_48, string);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_47.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        830,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_48.live()
                        }),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::JobTaskPending(platform)),
                expected_result: false,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_52, string);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_51.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        831,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_52.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.JobTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_52.live()
                        }),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"dispatcher.pending_background_jobs_.size()".as_ptr(),
                c"0u".as_ptr(),
                &vector_Job_ptr::size(&raw const (*dispatcher).pending_background_jobs_),
                &0,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor(
                        t_55.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        833,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"dispatcher.finalizable_jobs_.size()".as_ptr(),
                c"2u".as_ptr(),
                &vector_Job_ptr::size(&raw const (*dispatcher).finalizable_jobs_),
                &2,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_56, Message);
                    rt::temp!(t_58, AssertHelper);
                    Message::ctor(t_56.p());
                    let a_57 = t_56.live() as *const Message;
                    AssertHelper::ctor(
                        t_58.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        834,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_58.live(), a_57);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_atomic_State_State(
                &raw mut gtest_ar,
                c"dispatcher.GetJobFor(shared_1, base::MutexGuard(&dispatcher.mutex_)) ->state".as_ptr(),
                c"LazyCompileDispatcher::Job::State::kReadyToFinalize".as_ptr(),
                &raw const (*LazyCompileDispatcher::GetJobFor(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared_1),
                    &rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex_)).0,
                ))
                .state,
                &lazy_compile_dispatcher_job_state::kReadyToFinalize,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_59, Message);
                    rt::temp!(t_61, AssertHelper);
                    Message::ctor(t_59.p());
                    let a_60 = t_59.live() as *const Message;
                    AssertHelper::ctor(
                        t_61.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        838,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_61.live(), a_60);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_atomic_State_State(
                &raw mut gtest_ar,
                c"dispatcher.GetJobFor(shared_2, base::MutexGuard(&dispatcher.mutex_)) ->state".as_ptr(),
                c"LazyCompileDispatcher::Job::State::kReadyToFinalize".as_ptr(),
                &raw const (*LazyCompileDispatcher::GetJobFor(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared_2),
                    &rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex_)).0,
                ))
                .state,
                &lazy_compile_dispatcher_job_state::kReadyToFinalize,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_62, Message);
                    rt::temp!(t_64, AssertHelper);
                    Message::ctor(t_62.p());
                    let a_63 = t_62.live() as *const Message;
                    AssertHelper::ctor(
                        t_64.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        842,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_64.live(), a_63);
                }
                return;
            }
        }
        // Now grant a lot of idle time and freeze time.
        MockPlatform::RunIdleTask(platform, 1000.0, 0.0);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LazyCompileDispatcher::IsEnqueued(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared_1),
                )),
                expected_result: false,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_65, Message);
                    rt::temp!(t_68, string);
                    rt::temp!(t_67, AssertHelper);
                    Message::ctor(t_65.p());
                    let a_66 = t_65.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_67.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        847,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_68.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared_1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_68.live()
                        }),
                    );
                    AssertHelper::op_assign(t_67.live(), a_66);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LazyCompileDispatcher::IsEnqueued(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared_2),
                )),
                expected_result: false,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_69, Message);
                    rt::temp!(t_72, string);
                    rt::temp!(t_71, AssertHelper);
                    Message::ctor(t_69.p());
                    let a_70 = t_69.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_71.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        848,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_72.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared_2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_72.live()
                        }),
                    );
                    AssertHelper::op_assign(t_71.live(), a_70);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared_1.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_73, Message);
                    rt::temp!(t_76, string);
                    rt::temp!(t_75, AssertHelper);
                    Message::ctor(t_73.p());
                    let a_74 = t_73.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_75.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        849,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_76.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_1->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_76.live()
                        }),
                    );
                    AssertHelper::op_assign(t_75.live(), a_74);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared_2.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_77, Message);
                    rt::temp!(t_80, string);
                    rt::temp!(t_79, AssertHelper);
                    Message::ctor(t_77.p());
                    let a_78 = t_77.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_79.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        850,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_80.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_2->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_80.live()
                        }),
                    );
                    AssertHelper::op_assign(t_79.live(), a_78);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::IdleTaskPending(platform)),
                expected_result: false,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_81, Message);
                    rt::temp!(t_84, string);
                    rt::temp!(t_83, AssertHelper);
                    Message::ctor(t_81.p());
                    let a_82 = t_81.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_83.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        851,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_84.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_84.live()
                        }),
                    );
                    AssertHelper::op_assign(t_83.live(), a_82);
                }
                return;
            }
        }
        LazyCompileDispatcher::AbortAll(dispatcher);
    }
}

pub static LazyCompileDispatcherTest_CompileMultipleOnBackgroundThread_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LazyCompileDispatcherTest_CompileMultipleOnBackgroundThread_Test_test_info_() {
    *LazyCompileDispatcherTest_CompileMultipleOnBackgroundThread_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4501_64501);
        string::ctor_0(t_1.p(), c"LazyCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompileMultipleOnBackgroundThread".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    793,
                );
                t_2.live()
            },
            GetTypeId_LazyCompileDispatcherTest(),
            SuiteApiResolver::<LazyCompileDispatcherTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_0c6fd(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                793,
            ),
            SuiteApiResolver::<LazyCompileDispatcherTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6f5f0(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                793,
            ),
            __Cr_unique_ptr_4501_64501::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LazyCompileDispatcherTest_CompileMultipleOnBackgroundThread_Test>,
                >(TestFactoryImpl::<
                    LazyCompileDispatcherTest_CompileMultipleOnBackgroundThread_Test,
                >::internal_new_2a4c9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LazyCompileDispatcherTest_CompileMultipleOnBackgroundThread_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LazyCompileDispatcherTest::dtor(this as *mut LazyCompileDispatcherTest); }
}
