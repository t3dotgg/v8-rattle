// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/heap-allocator-unittest.cc

use crate::include::v8_internal::KB;
use crate::include::v8_isolate::Isolate_Scope;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::{Stack, Stack_PreventNonDefaultParameters, Thread, Thread_Options};
use crate::src::common::globals::{AllocationHint, allocation_type, kMaxRegularHeapObjectSize, kTaggedAligned, thread_kind};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_PersistentHandles;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::HandleScope;
use crate::src::heap::allocation_result::allocation_origin;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::heap::heap_controller::HeapLimits;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::slots::MemsetTagged_CompressedObjectSlot;
use crate::src::objects::tagged::Tagged_MaybeObject;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_4879, make_unique_f829, unique_ptr_4164, unique_ptr_5360,
};
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_6b82;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    internal_GetTypeId_TestWithIsolate_417_06a64, internal_SuiteApiResolver_TestWithIsolate_ac8b2,
};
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
        rt::large!(local_heap, LocalHeap);
        LocalHeap::ctor(
            local_heap,
            (*this).heap_,
            thread_kind::kBackground,
            unique_ptr_PersistentHandles::new_48cf(std::ptr::null_mut::<rt::c_void>()),
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _local_heap = rt::guard(local_heap);
        let _unparked_scope = rt::scoped(UnparkedScope::new(local_heap));
        let result = LocalHeap::AllocateRawWith_0(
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
    pub base: internal_TestWithIsolate,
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
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let i_isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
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
        string::ctor_0(t_1.p(), c"HeapAllocatorTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    44,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/heap-allocator-unittest.cc".as_ptr(),
                44,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/heap-allocator-unittest.cc".as_ptr(),
                44,
            ),
            unique_ptr_5360::release({
                *t_4.p() = make_unique_4879();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapAllocatorTest_BackgroundLightRetryAtHeapLimit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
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
        rt::large!(thread, LightRetryBackgroundThread);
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
    pub base: internal_TestWithIsolate,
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
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const HeapAllocatorTest_TryResizeLargeObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let i_isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let allocator = LocalHeap::allocator(Isolate::main_thread_local_heap(i_isolate));
        let _isolate_scope = rt::scoped(Isolate_Scope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let kInitialElements = (64 * KB) as u32;
        let kResizedElements: u32 = 131072;
        let array = FactoryBase_Factory::NewFixedArray(
            Isolate::factory(i_isolate) as *mut FactoryBase_Factory,
            kInitialElements,
            allocation_type::kYoung,
            AllocationHint::new().WithMayGrow(),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(i_isolate);
        for i in kInitialElements..kResizedElements {
            rt::check!(HeapAllocator::TryResizeLargeObject(allocator, array.op_deref().base, TaggedArrayBase_FixedArray_Object::SizeFor(i as i32) as usize, TaggedArrayBase_FixedArray_Object::SizeFor(i.wrapping_add(1) as i32) as usize), V8_Fatal, c"allocator->TryResizeLargeObject( *array, FixedArray::SizeFor(static_cast<int>(i)), FixedArray::SizeFor(static_cast<int>(i + 1)))");
            TaggedArrayBase_FixedArray_Object::set_capacity(
                array.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i.wrapping_add(1),
            );
            MemsetTagged_CompressedObjectSlot(
                TaggedArrayBase_FixedArray_Object::RawFieldOfElementAt(
                    array.op_deref().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                )
                .base,
                Tagged_MaybeObject::new_ReadOnly_Undefined(roots.undefined_value()),
                1,
            );
            if i % 20_000 == 0 {
                v8_TestWithIsolate::InvokeMinorGC(this as *mut v8_TestWithIsolate, std::ptr::null_mut::<Isolate>());
            }
        }
        let _cmp = CmpEQImpl_6b82(
            roots.undefined_value(),
            TaggedArrayBase_FixedArray_Object::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                0,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"roots.undefined_value() == array->get(0)");
        let _cmp = CmpEQImpl_6b82(
            roots.undefined_value(),
            TaggedArrayBase_FixedArray_Object::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                kInitialElements.wrapping_sub(1),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"roots.undefined_value() == array->get(kInitialElements - 1)");
        let _cmp = CmpEQImpl_6b82(
            roots.undefined_value(),
            TaggedArrayBase_FixedArray_Object::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                kInitialElements,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"roots.undefined_value() == array->get(kInitialElements)");
        let _cmp = CmpEQImpl_6b82(
            roots.undefined_value(),
            TaggedArrayBase_FixedArray_Object::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                kResizedElements.wrapping_sub(1),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"roots.undefined_value() == array->get(kResizedElements - 1)");
        v8_TestWithIsolate::InvokeMajorGC(this as *mut v8_TestWithIsolate, std::ptr::null_mut::<Isolate>());
    }
}

pub static HeapAllocatorTest_TryResizeLargeObject_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapAllocatorTest_TryResizeLargeObject_Test_test_info_() {
    *HeapAllocatorTest_TryResizeLargeObject_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4164);
        string::ctor_0(t_1.p(), c"HeapAllocatorTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    63,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/heap-allocator-unittest.cc".as_ptr(),
                63,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/heap-allocator-unittest.cc".as_ptr(),
                63,
            ),
            unique_ptr_4164::release({
                *t_4.p() = make_unique_f829();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapAllocatorTest_TryResizeLargeObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}
