// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/heap-allocator-unittest.cc

use crate::include::v8_internal::KB;
use crate::include::v8_isolate::Isolate_Scope;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_4164, unique_ptr_5360, unique_ptr_PersistentHandles};
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::{Stack, Stack_PreventNonDefaultParameters, Thread, Thread_Options};
use crate::src::common::globals::{AllocationHint, allocation_type, kMaxRegularHeapObjectSize, kTaggedAligned, thread_kind};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::HandleScope;
use crate::src::heap::allocation_result::allocation_origin;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::heap::heap_controller::HeapLimits;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::slots::MemsetTagged_T;
use crate::src::objects::tagged::Tagged_MaybeObject;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_6b82;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::internal_GetTypeId_TestWithIsolate_417_06a64;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithIsolate, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LightRetryBackgroundThread {
    pub base: Thread,
    pub heap_: *mut Heap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LightRetryBackgroundThread_vtable {
    pub destroy: unsafe fn(*mut LightRetryBackgroundThread),
    pub delete: unsafe fn(*mut LightRetryBackgroundThread),
    pub Run: unsafe fn(*mut LightRetryBackgroundThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut LightRetryBackgroundThread),
    pub Dispatch: unsafe fn(*mut LightRetryBackgroundThread),
}

impl rt::Destroy for LightRetryBackgroundThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut LightRetryBackgroundThread) { LightRetryBackgroundThread::dtor(this) }
}

pub static LightRetryBackgroundThread_VTABLE: rt::Const<(rt::VTable<LightRetryBackgroundThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LightRetryBackgroundThread_vtable {
            destroy: LightRetryBackgroundThread::dtor,
            delete: |p0| unsafe {
                LightRetryBackgroundThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: LightRetryBackgroundThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl LightRetryBackgroundThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"LightRetryBackgroundThread".as_ptr(), 0));
        (*this).base.vptr = &raw const LightRetryBackgroundThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(local_heap, LocalHeap);
        LocalHeap::ctor(
            local_heap,
            (*this).heap_,
            thread_kind::kBackground,
            unique_ptr_PersistentHandles::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _local_heap = rt::guard(local_heap);
        let _unparked_scope = rt::scoped(UnparkedScope::new(local_heap));
        let result = LocalHeap::AllocateRawWith::<0>(
            local_heap,
            kMaxRegularHeapObjectSize * 2,
            allocation_type::kOld,
            allocation_origin::kRuntime,
            kTaggedAligned,
            AllocationHint::new(),
        );
        rt::check!(result.is_null(), V8_Fatal, c"result.is_null()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test_vtable {
    pub destroy: unsafe fn(*mut HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test),
    pub delete: unsafe fn(*mut HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test),
    pub SetUp: unsafe fn(*mut HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test),
    pub TearDown: unsafe fn(*mut HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test),
    pub TestBody: unsafe fn(*mut HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test),
    pub Setup: unsafe fn(
        *mut HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test_VTABLE: rt::Const<(
    rt::VTable<HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test_vtable {
        destroy: HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test::dtor,
        delete: |p0| unsafe {
            HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let i_isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let heap = Isolate::heap(i_isolate);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let initial_max_old_generation_size = HeapLimits::max_old_generation_size(Heap::limits(heap));
        HeapLimits::SetMaximumSizes(Heap::limits(heap), 0, 0);
        rt::check!(!Heap::CanExpandOldGeneration(heap, 0), V8_Fatal, c"!heap->CanExpandOldGeneration(0)");
        LocalIsolate::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_8e949(
            Isolate::main_thread_local_isolate(i_isolate),
            HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test_TestBody_Lambda {
                heap,
                initial_max_old_generation_size,
            },
        );
    }
}

pub static HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test_test_info_() {
    *HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5360);
        string::ctor_0(t_1.p(), c"HeapAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BackgroundLightRetryAtHeapLimit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/heap-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    44,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/heap-allocator-unittest.cc".as_ptr(),
                44,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/heap-allocator-unittest.cc".as_ptr(),
                44,
            ),
            unique_ptr_5360::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test>>(
                    TestFactoryImpl::<HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test>::internal_new_94b6d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test_TestBody_Lambda {
    pub heap: *mut Heap,
    pub initial_max_old_generation_size: usize,
}

impl HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        rt::local!(thread, LightRetryBackgroundThread);
        LightRetryBackgroundThread::ctor(thread, (*this).heap);
        let _thread = rt::guard(thread);
        rt::check!(Thread::Start(thread as *mut Thread), V8_Fatal, c"thread.Start()");
        Thread::Join(thread as *mut Thread);
        HeapLimits::SetMaximumSizes(Heap::limits((*this).heap), (*this).initial_max_old_generation_size, 0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapAllocatorTest_TryResizeLargeObject_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapAllocatorTest_TryResizeLargeObject_Test_vtable {
    pub destroy: unsafe fn(*mut HeapAllocatorTest_TryResizeLargeObject_Test),
    pub delete: unsafe fn(*mut HeapAllocatorTest_TryResizeLargeObject_Test),
    pub SetUp: unsafe fn(*mut HeapAllocatorTest_TryResizeLargeObject_Test),
    pub TearDown: unsafe fn(*mut HeapAllocatorTest_TryResizeLargeObject_Test),
    pub TestBody: unsafe fn(*mut HeapAllocatorTest_TryResizeLargeObject_Test),
    pub Setup: unsafe fn(*mut HeapAllocatorTest_TryResizeLargeObject_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapAllocatorTest_TryResizeLargeObject_Test_VTABLE: rt::Const<(
    rt::VTable<HeapAllocatorTest_TryResizeLargeObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapAllocatorTest_TryResizeLargeObject_Test_vtable {
        destroy: HeapAllocatorTest_TryResizeLargeObject_Test::dtor,
        delete: |p0| unsafe {
            HeapAllocatorTest_TryResizeLargeObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapAllocatorTest_TryResizeLargeObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapAllocatorTest_TryResizeLargeObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const HeapAllocatorTest_TryResizeLargeObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let i_isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let allocator = LocalHeap::allocator(Isolate::main_thread_local_heap(i_isolate));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let kInitialElements = (64 * KB) as u32;
        let kResizedElements: u32 = 2 * (64 * KB) as u32;
        let array = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
            kInitialElements,
            allocation_type::kYoung,
            AllocationHint::new().WithMayGrow(),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(i_isolate);
        for i in kInitialElements..kResizedElements {
            rt::check!(HeapAllocator::TryResizeLargeObject(allocator, array.internal_op_deref_const_a21ff().base, TaggedArrayBase_FixedArray_Object::internal_SizeFor_i32_c090c(i as i32) as usize, TaggedArrayBase_FixedArray_Object::internal_SizeFor_i32_c090c(i.wrapping_add(1) as i32) as usize), V8_Fatal, c"allocator->TryResizeLargeObject( *array, FixedArray::SizeFor(static_cast<int>(i)), FixedArray::SizeFor(static_cast<int>(i + 1)))");
            TaggedArrayBase_FixedArray_Object::internal_set_capacity_u32_00a75(
                array.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i.wrapping_add(1),
            );
            MemsetTagged_T::<CompressedObjectSlot>(
                TaggedArrayBase_FixedArray_Object::internal_RawFieldOfElementAt_u32_const_0861e(
                    array.internal_op_deref_const_a21ff().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                )
                .base,
                Tagged_MaybeObject::internal_new_T_674_a92d7::<Undefined>(roots.undefined_value()),
                1,
            );
            if i % 20_000 == 0 {
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMinorGC(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    std::ptr::null_mut::<Isolate>(),
                );
            }
        }
        let _cmp = CmpEQImpl_6b82(
            roots.undefined_value(),
            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                array.internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                0,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"roots.undefined_value() == array->get(0)");
        let _cmp = CmpEQImpl_6b82(
            roots.undefined_value(),
            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                array.internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                (64 * KB) as u32 - 1,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"roots.undefined_value() == array->get(kInitialElements - 1)");
        let _cmp = CmpEQImpl_6b82(
            roots.undefined_value(),
            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                array.internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                kInitialElements,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"roots.undefined_value() == array->get(kInitialElements)");
        let _cmp = CmpEQImpl_6b82(
            roots.undefined_value(),
            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                array.internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                2 * (64 * KB) as u32 - 1,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"roots.undefined_value() == array->get(kResizedElements - 1)");
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<Isolate>(),
        );
    }
}

pub static HeapAllocatorTest_TryResizeLargeObject_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapAllocatorTest_TryResizeLargeObject_Test_test_info_() {
    *HeapAllocatorTest_TryResizeLargeObject_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4164);
        string::ctor_0(t_1.p(), c"HeapAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryResizeLargeObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/heap-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    63,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/heap-allocator-unittest.cc".as_ptr(),
                63,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/heap-allocator-unittest.cc".as_ptr(),
                63,
            ),
            unique_ptr_4164::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapAllocatorTest_TryResizeLargeObject_Test>>(
                    TestFactoryImpl::<HeapAllocatorTest_TryResizeLargeObject_Test>::internal_new_efaeb(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapAllocatorTest_TryResizeLargeObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
