// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/local-heap-unittest.cc

use crate::include::v8_callbacks::GCType;
use crate::include::v8_isolate::Isolate_Scope;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{Stack, Stack_PreventNonDefaultParameters, Thread, Thread_Options};
use crate::src::common::globals::{AllocationHint, allocation_type, kRelaxedLoad, thread_kind};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_PersistentHandles;
use crate::src::copies::lib::__optional::optional::optional_UnparkedScope;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle_HeapNumber, HandleScope, Handle_FixedArray};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::gc_callbacks::{GCCallbacksInSafepoint, GCRootsProvider, GCRootsProviderScope};
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::safepoint::IsolateSafepoint;
use crate::src::objects::casting::{Cast_FixedArray_FixedArray_Handle, Cast_HeapNumber_Object_Tagged};
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::tagged::{Tagged_FixedArray, Tagged_Object};
use crate::src::objects::visitors::{RootVisitor, RootVisitor_vtable, root};
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_f64_i32;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_c155_712_3c155, __Cr_make_unique_f65e_712_7f65e, __Cr_unique_ptr_e71b_ae71b, make_unique_6dad,
    make_unique_BackgroundThread_Heap_ptr_ref_0, make_unique_DirectPointerUser_0, make_unique_a4c6, make_unique_a572,
    make_unique_d9a7, unique_ptr_4364, unique_ptr_60e3, unique_ptr_a707, unique_ptr_c10d,
};
use crate::test_::unittests::copies::lib::array::array_GCEpilogue_3;
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_LocalHeap_ptr_LocalHeap_ptr;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    internal_GetTypeId_TestWithIsolate_417_06a64, internal_SuiteApiResolver_TestWithIsolate_ac8b2,
};
use crate::test_::unittests::heap::heap_utils::{InvokeAtomicMajorGC, ManualGCScope};
use crate::test_::unittests::test_utils::{WithIsolateMixin_TestWithPlatform, internal_TestWithIsolate, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeapTest_Initialize_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeapTest_Initialize_Test_vtable {
    pub destroy: unsafe fn(*mut LocalHeapTest_Initialize_Test),
    pub delete: unsafe fn(*mut LocalHeapTest_Initialize_Test),
    pub SetUp: unsafe fn(*mut LocalHeapTest_Initialize_Test),
    pub TearDown: unsafe fn(*mut LocalHeapTest_Initialize_Test),
    pub TestBody: unsafe fn(*mut LocalHeapTest_Initialize_Test),
    pub Setup: unsafe fn(*mut LocalHeapTest_Initialize_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LocalHeapTest_Initialize_Test_VTABLE: rt::Const<(rt::VTable<LocalHeapTest_Initialize_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LocalHeapTest_Initialize_Test_vtable {
            destroy: LocalHeapTest_Initialize_Test::dtor,
            delete: |p0| unsafe {
                LocalHeapTest_Initialize_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: LocalHeapTest_Initialize_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LocalHeapTest_Initialize_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const LocalHeapTest_Initialize_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let heap = Isolate::heap(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        IsolateSafepoint::AssertMainThreadIsOnlyThread(Heap::safepoint(heap));
    }
}

pub static LocalHeapTest_Initialize_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LocalHeapTest_Initialize_Test_test_info_() {
    *LocalHeapTest_Initialize_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4364);
        string::ctor_0(t_1.p(), c"LocalHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Initialize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/local-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    24,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/local-heap-unittest.cc".as_ptr(),
                24,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/local-heap-unittest.cc".as_ptr(),
                24,
            ),
            unique_ptr_4364::release({
                *t_4.p() = make_unique_6dad();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalHeapTest_Initialize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeapTest_Current_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeapTest_Current_Test_vtable {
    pub destroy: unsafe fn(*mut LocalHeapTest_Current_Test),
    pub delete: unsafe fn(*mut LocalHeapTest_Current_Test),
    pub SetUp: unsafe fn(*mut LocalHeapTest_Current_Test),
    pub TearDown: unsafe fn(*mut LocalHeapTest_Current_Test),
    pub TestBody: unsafe fn(*mut LocalHeapTest_Current_Test),
    pub Setup: unsafe fn(*mut LocalHeapTest_Current_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LocalHeapTest_Current_Test_VTABLE: rt::Const<(rt::VTable<LocalHeapTest_Current_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LocalHeapTest_Current_Test_vtable {
            destroy: LocalHeapTest_Current_Test::dtor,
            delete: |p0| unsafe {
                LocalHeapTest_Current_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: LocalHeapTest_Current_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LocalHeapTest_Current_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) = &raw const LocalHeapTest_Current_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _cmp = CmpEQImpl_LocalHeap_ptr_LocalHeap_ptr(
            LocalHeap::Current(),
            Isolate::main_thread_local_heap(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
        );
        rt::check!(_cmp, V8_Fatal, c"LocalHeap::Current() == i_isolate()->main_thread_local_heap()");
        rt::check!(
            LocalHeap::is_main_thread(LocalHeap::Current()),
            V8_Fatal,
            c"LocalHeap::Current()->is_main_thread()"
        );
    }
}

pub static LocalHeapTest_Current_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LocalHeapTest_Current_Test_test_info_() {
    *LocalHeapTest_Current_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c10d);
        string::ctor_0(t_1.p(), c"LocalHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Current".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/local-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    29,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/local-heap-unittest.cc".as_ptr(),
                29,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/local-heap-unittest.cc".as_ptr(),
                29,
            ),
            unique_ptr_c10d::release({
                *t_4.p() = __Cr_make_unique_c155_712_3c155();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalHeapTest_Current_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundThread {
    pub base: Thread,
    pub heap_: *mut Heap,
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
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"BackgroundThread".as_ptr(), 0));
        (*this).base.vptr = &raw const BackgroundThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::check!(LocalHeap::TryGetCurrent().is_null(), V8_Fatal, c"(LocalHeap::TryGetCurrent()) == nullptr");
        {
            rt::large!(lh, LocalHeap);
            LocalHeap::ctor(
                lh,
                (*this).heap_,
                thread_kind::kBackground,
                unique_ptr_PersistentHandles::new_48cf(std::ptr::null_mut::<rt::c_void>()),
                Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
            );
            let _lh = rt::guard(lh);
            let _cmp = CmpEQImpl_LocalHeap_ptr_LocalHeap_ptr(lh, LocalHeap::Current());
            rt::check!(_cmp, V8_Fatal, c"&lh == LocalHeap::Current()");
        }
        rt::check!(LocalHeap::TryGetCurrent().is_null(), V8_Fatal, c"(LocalHeap::TryGetCurrent()) == nullptr");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeapTest_CurrentBackground_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeapTest_CurrentBackground_Test_vtable {
    pub destroy: unsafe fn(*mut LocalHeapTest_CurrentBackground_Test),
    pub delete: unsafe fn(*mut LocalHeapTest_CurrentBackground_Test),
    pub SetUp: unsafe fn(*mut LocalHeapTest_CurrentBackground_Test),
    pub TearDown: unsafe fn(*mut LocalHeapTest_CurrentBackground_Test),
    pub TestBody: unsafe fn(*mut LocalHeapTest_CurrentBackground_Test),
    pub Setup: unsafe fn(*mut LocalHeapTest_CurrentBackground_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LocalHeapTest_CurrentBackground_Test_VTABLE: rt::Const<(
    rt::VTable<LocalHeapTest_CurrentBackground_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LocalHeapTest_CurrentBackground_Test_vtable {
        destroy: LocalHeapTest_CurrentBackground_Test::dtor,
        delete: |p0| unsafe {
            LocalHeapTest_CurrentBackground_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LocalHeapTest_CurrentBackground_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LocalHeapTest_CurrentBackground_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const LocalHeapTest_CurrentBackground_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let heap = Isolate::heap(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let mut thread = make_unique_BackgroundThread_Heap_ptr_ref_0(heap);
        let _thread = rt::guard(&raw mut thread);
        rt::check!(Thread::Start(thread.op_arrow() as *mut Thread), V8_Fatal, c"thread->Start()");
        Thread::Join(thread.op_arrow() as *mut Thread);
    }
}

pub static LocalHeapTest_CurrentBackground_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LocalHeapTest_CurrentBackground_Test_test_info_() {
    *LocalHeapTest_CurrentBackground_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a707);
        string::ctor_0(t_1.p(), c"LocalHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CurrentBackground".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/local-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    54,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/local-heap-unittest.cc".as_ptr(),
                54,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/local-heap-unittest.cc".as_ptr(),
                54,
            ),
            unique_ptr_a707::release({
                *t_4.p() = make_unique_a4c6();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalHeapTest_CurrentBackground_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCEpilogue {
    pub was_invoked_: bool,
    pub started_: bool,
    pub stop_requested_: bool,
    pub mutex_: Mutex,
    pub cv_: ConditionVariable,
}

impl rt::Destroy for GCEpilogue {
    #[inline(always)]
    unsafe fn destroy(this: *mut GCEpilogue) { GCEpilogue::dtor(this) }
}

impl GCEpilogue {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).was_invoked_ = false;
        (*this).started_ = false;
        (*this).stop_requested_ = false;
        Mutex::ctor(&raw mut (*this).mutex_);
        ConditionVariable::ctor(&raw mut (*this).cv_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ConditionVariable::dtor(&raw mut (*this).cv_);
        Mutex::dtor(&raw mut (*this).mutex_);
    }

    #[inline]
    pub unsafe fn Callback(data: *mut rt::c_void) { (*(data as *mut Self)).was_invoked_ = true; }

    #[inline]
    pub unsafe fn NotifyStarted(this: *mut Self) {
        let _lock_guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        (*this).started_ = true;
        ConditionVariable::NotifyOne(&raw mut (*this).cv_);
    }

    #[inline]
    pub unsafe fn WaitUntilStarted(this: *mut Self) {
        let _lock_guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        while !(*this).started_ {
            ConditionVariable::Wait(&raw mut (*this).cv_, &raw mut (*this).mutex_);
        }
    }

    #[inline]
    pub unsafe fn RequestStop(this: *mut Self) {
        let _lock_guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        (*this).stop_requested_ = true;
    }

    #[inline]
    pub unsafe fn StopRequested(this: *mut Self) -> bool {
        let _lock_guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        (*this).stop_requested_
    }

    #[inline]
    pub unsafe fn WasInvoked(this: *mut Self) -> bool { (*this).was_invoked_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundThreadForGCEpilogue {
    pub base: Thread,
    pub heap_: *mut Heap,
    pub parked_: bool,
    pub epilogue_: *mut GCEpilogue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundThreadForGCEpilogue_vtable {
    pub destroy: unsafe fn(*mut BackgroundThreadForGCEpilogue),
    pub delete: unsafe fn(*mut BackgroundThreadForGCEpilogue),
    pub Run: unsafe fn(*mut BackgroundThreadForGCEpilogue),
    pub NotifyStartedAndDispatch: unsafe fn(*mut BackgroundThreadForGCEpilogue),
    pub Dispatch: unsafe fn(*mut BackgroundThreadForGCEpilogue),
}

pub static BackgroundThreadForGCEpilogue_VTABLE: rt::Const<(rt::VTable<BackgroundThreadForGCEpilogue_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BackgroundThreadForGCEpilogue_vtable {
            destroy: BackgroundThreadForGCEpilogue::dtor,
            delete: |p0| unsafe {
                BackgroundThreadForGCEpilogue::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: BackgroundThreadForGCEpilogue::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl BackgroundThreadForGCEpilogue {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap, parked: bool, epilogue: *mut GCEpilogue) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"BackgroundThread".as_ptr(), 0));
        (*this).base.vptr = &raw const BackgroundThreadForGCEpilogue_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).parked_ = parked;
        (*this).epilogue_ = epilogue;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::large!(lh, LocalHeap);
        LocalHeap::ctor(
            lh,
            (*this).heap_,
            thread_kind::kBackground,
            unique_ptr_PersistentHandles::new_48cf(std::ptr::null_mut::<rt::c_void>()),
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _lh = rt::guard(lh);
        let mut unparked_scope = optional_UnparkedScope::new();
        let _unparked_scope = rt::guard(&raw mut unparked_scope);
        if !(*this).parked_ {
            optional_UnparkedScope::emplace_LocalHeap_ptr_0(&raw mut unparked_scope, &mut { lh });
        }
        {
            let mut nested_unparked_scope = optional_UnparkedScope::new();
            let _nested_unparked_scope = rt::guard(&raw mut nested_unparked_scope);
            if (*this).parked_ {
                optional_UnparkedScope::emplace_LocalHeap_ptr_0(&raw mut nested_unparked_scope, &mut { lh });
            }
            LocalHeap::AddGCEpilogueCallback(
                lh,
                Some(GCEpilogue::Callback),
                (*this).epilogue_ as *mut rt::c_void,
                GCCallbacksInSafepoint::kAll,
            );
        }
        GCEpilogue::NotifyStarted((*this).epilogue_);
        while !GCEpilogue::StopRequested((*this).epilogue_) {
            LocalHeap::Safepoint(lh);
        }
        {
            let mut nested_unparked_scope = optional_UnparkedScope::new();
            let _nested_unparked_scope_2 = rt::guard(&raw mut nested_unparked_scope);
            if (*this).parked_ {
                optional_UnparkedScope::emplace_LocalHeap_ptr_0(&raw mut nested_unparked_scope, &mut { lh });
            }
            LocalHeap::RemoveGCEpilogueCallback(lh, Some(GCEpilogue::Callback), (*this).epilogue_ as *mut rt::c_void);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeapTest_GCEpilogue_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeapTest_GCEpilogue_Test_vtable {
    pub destroy: unsafe fn(*mut LocalHeapTest_GCEpilogue_Test),
    pub delete: unsafe fn(*mut LocalHeapTest_GCEpilogue_Test),
    pub SetUp: unsafe fn(*mut LocalHeapTest_GCEpilogue_Test),
    pub TearDown: unsafe fn(*mut LocalHeapTest_GCEpilogue_Test),
    pub TestBody: unsafe fn(*mut LocalHeapTest_GCEpilogue_Test),
    pub Setup: unsafe fn(*mut LocalHeapTest_GCEpilogue_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LocalHeapTest_GCEpilogue_Test_VTABLE: rt::Const<(rt::VTable<LocalHeapTest_GCEpilogue_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LocalHeapTest_GCEpilogue_Test_vtable {
            destroy: LocalHeapTest_GCEpilogue_Test::dtor,
            delete: |p0| unsafe {
                LocalHeapTest_GCEpilogue_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: LocalHeapTest_GCEpilogue_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LocalHeapTest_GCEpilogue_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const LocalHeapTest_GCEpilogue_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let heap = Isolate::heap(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let lh = Heap::main_thread_local_heap(heap);
        let mut epilogue = rt::room!(array_GCEpilogue_3);
        array_GCEpilogue_3::ctor(&raw mut epilogue);
        let _epilogue = rt::guard(&raw mut epilogue);
        LocalHeap::AddGCEpilogueCallback(
            lh,
            Some(GCEpilogue::Callback),
            array_GCEpilogue_3::op_index(&raw mut epilogue, 0) as *mut rt::c_void,
            GCCallbacksInSafepoint::kAll,
        );
        let mut thread1 = make_unique_d9a7(heap, true, array_GCEpilogue_3::op_index(&raw mut epilogue, 1));
        let _thread1 = rt::guard(&raw mut thread1);
        let mut thread2 = make_unique_d9a7(heap, false, array_GCEpilogue_3::op_index(&raw mut epilogue, 2));
        let _thread2 = rt::guard(&raw mut thread2);
        rt::check!(Thread::Start(thread1.op_arrow() as *mut Thread), V8_Fatal, c"thread1->Start()");
        rt::check!(Thread::Start(thread2.op_arrow() as *mut Thread), V8_Fatal, c"thread2->Start()");
        GCEpilogue::WaitUntilStarted(array_GCEpilogue_3::op_index(&raw mut epilogue, 1));
        GCEpilogue::WaitUntilStarted(array_GCEpilogue_3::op_index(&raw mut epilogue, 2));
        InvokeAtomicMajorGC(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        GCEpilogue::RequestStop(array_GCEpilogue_3::op_index(&raw mut epilogue, 1));
        GCEpilogue::RequestStop(array_GCEpilogue_3::op_index(&raw mut epilogue, 2));
        Thread::Join(thread1.op_arrow() as *mut Thread);
        Thread::Join(thread2.op_arrow() as *mut Thread);
        LocalHeap::RemoveGCEpilogueCallback(
            lh,
            Some(GCEpilogue::Callback),
            array_GCEpilogue_3::op_index(&raw mut epilogue, 0) as *mut rt::c_void,
        );
        for e in
            rt::each(array_GCEpilogue_3::begin(&raw mut epilogue).__i_, array_GCEpilogue_3::end(&raw mut epilogue).__i_)
        {
            rt::check!(GCEpilogue::WasInvoked(e), V8_Fatal, c"e.WasInvoked()");
        }
    }
}

pub static LocalHeapTest_GCEpilogue_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LocalHeapTest_GCEpilogue_Test_test_info_() {
    *LocalHeapTest_GCEpilogue_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e71b_ae71b);
        string::ctor_0(t_1.p(), c"LocalHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GCEpilogue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/local-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    139,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/local-heap-unittest.cc".as_ptr(),
                139,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/local-heap-unittest.cc".as_ptr(),
                139,
            ),
            __Cr_unique_ptr_e71b_ae71b::release({
                *t_4.p() = __Cr_make_unique_f65e_712_7f65e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalHeapTest_GCEpilogue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectPointerUser {
    pub base: GCRootsProvider,
    pub array_: Tagged_FixedArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectPointerUser_vtable {
    pub destroy: unsafe fn(*mut DirectPointerUser),
    pub delete: unsafe fn(*mut DirectPointerUser),
    pub Iterate: unsafe fn(*mut DirectPointerUser, *mut RootVisitor),
    pub GCEpilogueInSafepoint: unsafe fn(*mut DirectPointerUser, GCType),
}

pub static DirectPointerUser_VTABLE: rt::Const<(rt::VTable<DirectPointerUser_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DirectPointerUser_vtable {
            destroy: DirectPointerUser::dtor,
            delete: |p0| unsafe {
                DirectPointerUser::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Iterate: DirectPointerUser::Iterate,
            GCEpilogueInSafepoint: |p0, p1| unsafe {
                GCRootsProvider::GCEpilogueInSafepoint(p0 as *mut GCRootsProvider, p1)
            },
        },
    },));

impl DirectPointerUser {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCRootsProvider::dtor(this as *mut GCRootsProvider); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GCRootsProvider::new(), array_: Tagged_FixedArray::new() };
        this.base.vptr = &raw const DirectPointerUser_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn array(this: *const Self) -> Tagged_FixedArray { (*this).array_ }

    #[inline]
    pub unsafe fn set_array(this: *mut Self, array: Handle_FixedArray) { (*this).array_ = array.op_deref(); }

    #[inline]
    pub unsafe fn Iterate(this: *mut Self, v: *mut RootVisitor) {
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
            v,
            root::kStrongRoots,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut (*this).array_.base.base)),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeapTest_RootsProvider_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeapTest_RootsProvider_Test_vtable {
    pub destroy: unsafe fn(*mut LocalHeapTest_RootsProvider_Test),
    pub delete: unsafe fn(*mut LocalHeapTest_RootsProvider_Test),
    pub SetUp: unsafe fn(*mut LocalHeapTest_RootsProvider_Test),
    pub TearDown: unsafe fn(*mut LocalHeapTest_RootsProvider_Test),
    pub TestBody: unsafe fn(*mut LocalHeapTest_RootsProvider_Test),
    pub Setup: unsafe fn(*mut LocalHeapTest_RootsProvider_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LocalHeapTest_RootsProvider_Test_VTABLE: rt::Const<(rt::VTable<LocalHeapTest_RootsProvider_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LocalHeapTest_RootsProvider_Test_vtable {
            destroy: LocalHeapTest_RootsProvider_Test::dtor,
            delete: |p0| unsafe {
                LocalHeapTest_RootsProvider_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: LocalHeapTest_RootsProvider_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LocalHeapTest_RootsProvider_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const LocalHeapTest_RootsProvider_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let factory = Isolate::factory(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let _global_handle_scope =
            rt::scoped(HandleScope::new(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)));
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(&raw mut manual_gc_scope, v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let lh = Heap::main_thread_local_heap(Isolate::heap(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        )));
        let mut data = make_unique_DirectPointerUser_0();
        let _data = rt::guard(&raw mut data);
        let _roots_provider_scope = rt::scoped(GCRootsProviderScope::new(lh, data.get() as *mut GCRootsProvider));
        {
            let _handle_scope =
                rt::scoped(HandleScope::new(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)));
            let mut value = DirectHandle_HeapNumber::new_HeapNumber(FactoryBase_Factory::NewHeapNumber_0(
                factory as *mut FactoryBase_Factory,
                101.0,
            ));
            let array = Cast_FixedArray_FixedArray_Handle(
                FactoryBase_Factory::NewFixedArray(
                    factory as *mut FactoryBase_Factory,
                    3,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                ),
                SourceLocation::CurrentIfDebug(),
            );
            TaggedArrayBase_FixedArray_Object::set(
                array.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                2,
                Tagged_Object::new_TaggedImpl_1_usize(value.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            DirectPointerUser::set_array(data.op_arrow(), array);
        }
        v8_TestWithIsolate::InvokeMinorGC(
            this as *mut v8_TestWithIsolate,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
        );
        let mut value = TaggedArrayBase_FixedArray_Object::get_RelaxedLoadTag(
            DirectPointerUser::array(data.op_arrow()).op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            2,
            kRelaxedLoad,
        );
        let mut number = Cast_HeapNumber_Object_Tagged(value, SourceLocation::CurrentIfDebug());
        let _cmp = CmpEQImpl_f64_i32(HeapNumber::value(number.op_arrow()), 101);
        rt::check!(_cmp, V8_Fatal, c"number->value() == 101");
        v8_TestWithIsolate::InvokeMajorGC(
            this as *mut v8_TestWithIsolate,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
        );
        value = TaggedArrayBase_FixedArray_Object::get_RelaxedLoadTag(
            DirectPointerUser::array(data.op_arrow()).op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            2,
            kRelaxedLoad,
        );
        number = Cast_HeapNumber_Object_Tagged(value, SourceLocation::CurrentIfDebug());
        let _cmp = CmpEQImpl_f64_i32(HeapNumber::value(number.op_arrow()), 101);
        rt::check!(_cmp, V8_Fatal, c"number->value() == 101");
    }
}

pub static LocalHeapTest_RootsProvider_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LocalHeapTest_RootsProvider_Test_test_info_() {
    *LocalHeapTest_RootsProvider_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_60e3);
        string::ctor_0(t_1.p(), c"LocalHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RootsProvider".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/local-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    178,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/local-heap-unittest.cc".as_ptr(),
                178,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/local-heap-unittest.cc".as_ptr(),
                178,
            ),
            unique_ptr_60e3::release({
                *t_4.p() = make_unique_a572();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalHeapTest_RootsProvider_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}
