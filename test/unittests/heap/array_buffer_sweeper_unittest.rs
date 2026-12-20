// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/array-buffer-sweeper-unittest.cc

use crate::include::v8_array_buffer::{ArrayBuffer, ArrayBuffer_Allocator, backing_store_initialization_mode};
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_internal::MB;
use crate::include::v8_isolate::{Isolate_CreateParams, Isolate_Scope};
use crate::include::v8_local_handle::{
    HandleScope, Local_ArrayBuffer, Local_String_, Local_Value, MaybeLocal_ObjectTemplate, MaybeLocal_Value,
};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_persistent_handle::{Global_ArrayBuffer, PersistentBase_ArrayBuffer};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::common::globals::{AllocationHint, allocation_type};
use crate::src::copies::base::logging::CmpEQImpl_u32_usize;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_Allocator;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue_bool, FlagValue_usize, FlagValues, v8_flags};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::DirectHandle_FixedArray;
use crate::src::heap::array_buffer_sweeper::{ArrayBufferList, ArrayBufferSweeper};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::PagedSpace;
use crate::src::objects::casting::Cast_JSArrayBuffer_Object_Tagged;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::js_array_buffer::{ArrayBufferExtension, JSArrayBuffer};
use crate::src::objects::tagged::{Tagged_JSArrayBuffer, Tagged_Object};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_4691_712_c4691, __Cr_unique_ptr_085a_a085a, __Cr_unique_ptr_18f0_318f0, make_unique_0401,
    make_unique_360e, make_unique_3945, make_unique_5a39, make_unique_7ad7, make_unique_b5b3, make_unique_ca3c,
    make_unique_dd72, make_unique_f3e2, make_unique_fa84, unique_ptr_2add, unique_ptr_4192, unique_ptr_4b26,
    unique_ptr_60b9, unique_ptr_6d5c, unique_ptr_973d, unique_ptr_c862, unique_ptr_e9ee, unique_ptr_fd37,
};
use crate::test_::unittests::copies::lib::__vector::vector::vector_Handle_FixedArray;
use crate::test_::unittests::copies::src::base::logging::CmpNEImpl_NormalPage_ptr_NormalPage_ptr;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_0b55, GetTypeId_TestWithHeapInternalsAndContext, SuiteApiResolver_TestWithHeapInternalsAndContext,
    SuiteApiResolver_d705,
};
use crate::test_::unittests::heap::heap_utils::{
    AbandonCurrentlyFreeMemory, HeapInternalsBase, InvokeAtomicMajorGC, InvokeMajorGC,
    ManualEvacuationCandidatesSelectionScope, ManualGCScope, TestWithHeapInternals, TestWithPlatformAndHeapInternals,
};
use crate::test_::unittests::test_utils::{
    TestWithHeapInternalsAndContext, WithInternalIsolateMixin_091f, WithIsolateMixin_WithCppHeap_TestWithPlatform,
    WithIsolateScopeMixin_0583,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn IsTrackedYoung(heap: *mut Heap, extension: *mut ArrayBufferExtension) -> bool {
    let in_young =
        ArrayBufferList::ContainsSlow(ArrayBufferSweeper::young(Heap::array_buffer_sweeper(heap)), extension);
    let in_old = ArrayBufferList::ContainsSlow(ArrayBufferSweeper::old(Heap::array_buffer_sweeper(heap)), extension);
    rt::check!(!(in_young && in_old), V8_Fatal, c"!(in_young && in_old)");
    in_young
}

pub unsafe fn IsTrackedOld(heap: *mut Heap, extension: *mut ArrayBufferExtension) -> bool {
    let in_young =
        ArrayBufferList::ContainsSlow(ArrayBufferSweeper::young(Heap::array_buffer_sweeper(heap)), extension);
    let in_old = ArrayBufferList::ContainsSlow(ArrayBufferSweeper::old(Heap::array_buffer_sweeper(heap)), extension);
    rt::check!(!(in_young && in_old), V8_Fatal, c"!(in_young && in_old)");
    in_old
}

pub unsafe fn IsTracked_ArrayBufferExtension_ptr(heap: *mut Heap, extension: *mut ArrayBufferExtension) -> bool {
    let in_young =
        ArrayBufferList::ContainsSlow(ArrayBufferSweeper::young(Heap::array_buffer_sweeper(heap)), extension);
    let in_old = ArrayBufferList::ContainsSlow(ArrayBufferSweeper::old(Heap::array_buffer_sweeper(heap)), extension);
    rt::check!(!(in_young && in_old), V8_Fatal, c"!(in_young && in_old)");
    in_young || in_old
}

pub unsafe fn IsTracked(heap: *mut Heap, buffer: Tagged_JSArrayBuffer) -> bool {
    IsTracked_ArrayBufferExtension_ptr(heap, JSArrayBuffer::extension(buffer.op_arrow()))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperUninitializedTest {
    pub base: TestWithPlatformAndHeapInternals,
    pub save_flags_: SaveFlags,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperUninitializedTest_vtable {
    pub destroy: unsafe fn(*mut ArrayBufferSweeperUninitializedTest),
    pub delete: unsafe fn(*mut ArrayBufferSweeperUninitializedTest),
    pub SetUp: unsafe fn(*mut ArrayBufferSweeperUninitializedTest),
    pub TearDown: unsafe fn(*mut ArrayBufferSweeperUninitializedTest),
    pub TestBody: unsafe fn(*mut ArrayBufferSweeperUninitializedTest),
    pub Setup: unsafe fn(*mut ArrayBufferSweeperUninitializedTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ArrayBufferSweeperUninitializedTest_VTABLE: rt::Const<(
    rt::VTable<ArrayBufferSweeperUninitializedTest_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayBufferSweeperUninitializedTest_vtable {
        destroy: ArrayBufferSweeperUninitializedTest::dtor,
        delete: |p0| unsafe {
            ArrayBufferSweeperUninitializedTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ArrayBufferSweeperUninitializedTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithPlatformAndHeapInternals::ctor(this as *mut TestWithPlatformAndHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const ArrayBufferSweeperUninitializedTest_VTABLE.0.0.slots as *const rt::Table;
        SaveFlags::ctor(&raw mut (*this).save_flags_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const ArrayBufferSweeperUninitializedTest_VTABLE.0.0.slots as *const rt::Table;
        SaveFlags::dtor(&raw mut (*this).save_flags_);
        TestWithPlatformAndHeapInternals::dtor(this as *mut TestWithPlatformAndHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTest_ArrayBuffer_OnlyMC_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTest_ArrayBuffer_OnlyMC_Test_vtable {
    pub destroy: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_OnlyMC_Test),
    pub delete: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_OnlyMC_Test),
    pub SetUp: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_OnlyMC_Test),
    pub TearDown: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_OnlyMC_Test),
    pub TestBody: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_OnlyMC_Test),
    pub Setup:
        unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_OnlyMC_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ArrayBufferSweeperTest_ArrayBuffer_OnlyMC_Test_VTABLE: rt::Const<(
    rt::VTable<ArrayBufferSweeperTest_ArrayBuffer_OnlyMC_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayBufferSweeperTest_ArrayBuffer_OnlyMC_Test_vtable {
        destroy: ArrayBufferSweeperTest_ArrayBuffer_OnlyMC_Test::dtor,
        delete: |p0| unsafe {
            ArrayBufferSweeperTest_ArrayBuffer_OnlyMC_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ArrayBufferSweeperTest_ArrayBuffer_OnlyMC_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ArrayBufferSweeperTest_ArrayBuffer_OnlyMC_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const ArrayBufferSweeperTest_ArrayBuffer_OnlyMC_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).concurrent_array_buffer_sweeping, false);
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let isolate = WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        );
        let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            &raw mut no_stack_scanning,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        );
        let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
        let mut extension = std::ptr::null_mut::<ArrayBufferExtension>();
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let ab = ArrayBuffer::New_usize(isolate, 100, backing_store_initialization_mode::kZeroInitialized);
            let buf = Utils::OpenDirectHandle_ArrayBuffer_ptr(Local_ArrayBuffer::op_deref(&raw const ab), false);
            extension = JSArrayBuffer::extension(buf.op_arrow().op_arrow().op_arrow());
            rt::check!(
                if FlagValues::single_generation.to_bool() {
                    IsTrackedOld(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), extension)
                } else {
                    IsTrackedYoung(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), extension)
                },
                V8_Fatal,
                c"v8_flags.single_generation ? IsTrackedOld(heap(), extension) : IsTrackedYoung(heap(), extension)"
            );
            TestWithHeapInternals::InvokeAtomicMajorGC(this as *mut TestWithHeapInternals);
            rt::check!(
                IsTrackedOld(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), extension),
                V8_Fatal,
                c"IsTrackedOld(heap(), extension)"
            );
            TestWithHeapInternals::InvokeAtomicMajorGC(this as *mut TestWithHeapInternals);
            rt::check!(
                IsTrackedOld(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), extension),
                V8_Fatal,
                c"IsTrackedOld(heap(), extension)"
            );
        }
        TestWithHeapInternals::InvokeAtomicMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            !IsTracked_ArrayBufferExtension_ptr(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                extension
            ),
            V8_Fatal,
            c"!IsTracked(heap(), extension)"
        );
    }
}

pub static ArrayBufferSweeperTest_ArrayBuffer_OnlyMC_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ArrayBufferSweeperTest_ArrayBuffer_OnlyMC_Test_test_info_() {
    *ArrayBufferSweeperTest_ArrayBuffer_OnlyMC_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2add);
        string::ctor_0(t_1.p(), c"ArrayBufferSweeperTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ArrayBuffer_OnlyMC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    68,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                68,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                68,
            ),
            unique_ptr_2add::release({
                *t_4.p() = make_unique_ca3c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ArrayBufferSweeperTest_ArrayBuffer_OnlyMC_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTest_ArrayBuffer_OnlyScavenge_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTest_ArrayBuffer_OnlyScavenge_Test_vtable {
    pub destroy: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_OnlyScavenge_Test),
    pub delete: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_OnlyScavenge_Test),
    pub SetUp: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_OnlyScavenge_Test),
    pub TearDown: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_OnlyScavenge_Test),
    pub TestBody: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_OnlyScavenge_Test),
    pub Setup:
        unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_OnlyScavenge_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ArrayBufferSweeperTest_ArrayBuffer_OnlyScavenge_Test_VTABLE: rt::Const<(
    rt::VTable<ArrayBufferSweeperTest_ArrayBuffer_OnlyScavenge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayBufferSweeperTest_ArrayBuffer_OnlyScavenge_Test_vtable {
        destroy: ArrayBufferSweeperTest_ArrayBuffer_OnlyScavenge_Test::dtor,
        delete: |p0| unsafe {
            ArrayBufferSweeperTest_ArrayBuffer_OnlyScavenge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ArrayBufferSweeperTest_ArrayBuffer_OnlyScavenge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ArrayBufferSweeperTest_ArrayBuffer_OnlyScavenge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const ArrayBufferSweeperTest_ArrayBuffer_OnlyScavenge_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        if (*v8_flags.p()).scavenger_chaos_mode.to_bool() {
            return;
        }
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).concurrent_array_buffer_sweeping, false);
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let isolate = WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        );
        let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            &raw mut no_stack_scanning,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        );
        let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
        let mut extension = std::ptr::null_mut::<ArrayBufferExtension>();
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let ab = ArrayBuffer::New_usize(isolate, 100, backing_store_initialization_mode::kZeroInitialized);
            let buf = Utils::OpenDirectHandle_ArrayBuffer_ptr(Local_ArrayBuffer::op_deref(&raw const ab), false);
            extension = JSArrayBuffer::extension(buf.op_arrow().op_arrow().op_arrow());
            rt::check!(
                IsTrackedYoung(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), extension),
                V8_Fatal,
                c"IsTrackedYoung(heap(), extension)"
            );
            TestWithHeapInternals::InvokeAtomicMinorGC(this as *mut TestWithHeapInternals);
            rt::check!(
                IsTrackedYoung(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), extension),
                V8_Fatal,
                c"IsTrackedYoung(heap(), extension)"
            );
            TestWithHeapInternals::InvokeAtomicMajorGC(this as *mut TestWithHeapInternals);
            rt::check!(
                IsTrackedOld(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), extension),
                V8_Fatal,
                c"IsTrackedOld(heap(), extension)"
            );
        }
        TestWithHeapInternals::InvokeAtomicMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            !IsTracked_ArrayBufferExtension_ptr(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                extension
            ),
            V8_Fatal,
            c"!IsTracked(heap(), extension)"
        );
    }
}

pub static ArrayBufferSweeperTest_ArrayBuffer_OnlyScavenge_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ArrayBufferSweeperTest_ArrayBuffer_OnlyScavenge_Test_test_info_() {
    *ArrayBufferSweeperTest_ArrayBuffer_OnlyScavenge_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e9ee);
        string::ctor_0(t_1.p(), c"ArrayBufferSweeperTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ArrayBuffer_OnlyScavenge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    92,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                92,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                92,
            ),
            unique_ptr_e9ee::release({
                *t_4.p() = make_unique_b5b3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ArrayBufferSweeperTest_ArrayBuffer_OnlyScavenge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTest_ArrayBuffer_ScavengeAndMC_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTest_ArrayBuffer_ScavengeAndMC_Test_vtable {
    pub destroy: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_ScavengeAndMC_Test),
    pub delete: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_ScavengeAndMC_Test),
    pub SetUp: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_ScavengeAndMC_Test),
    pub TearDown: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_ScavengeAndMC_Test),
    pub TestBody: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_ScavengeAndMC_Test),
    pub Setup: unsafe fn(
        *mut ArrayBufferSweeperTest_ArrayBuffer_ScavengeAndMC_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ArrayBufferSweeperTest_ArrayBuffer_ScavengeAndMC_Test_VTABLE: rt::Const<(
    rt::VTable<ArrayBufferSweeperTest_ArrayBuffer_ScavengeAndMC_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayBufferSweeperTest_ArrayBuffer_ScavengeAndMC_Test_vtable {
        destroy: ArrayBufferSweeperTest_ArrayBuffer_ScavengeAndMC_Test::dtor,
        delete: |p0| unsafe {
            ArrayBufferSweeperTest_ArrayBuffer_ScavengeAndMC_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ArrayBufferSweeperTest_ArrayBuffer_ScavengeAndMC_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ArrayBufferSweeperTest_ArrayBuffer_ScavengeAndMC_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const ArrayBufferSweeperTest_ArrayBuffer_ScavengeAndMC_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        if (*v8_flags.p()).scavenger_chaos_mode.to_bool() {
            return;
        }
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).concurrent_array_buffer_sweeping, false);
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let isolate = WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        );
        let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            &raw mut no_stack_scanning,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        );
        let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
        let mut extension = std::ptr::null_mut::<ArrayBufferExtension>();
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let ab = ArrayBuffer::New_usize(isolate, 100, backing_store_initialization_mode::kZeroInitialized);
            let buf = Utils::OpenDirectHandle_ArrayBuffer_ptr(Local_ArrayBuffer::op_deref(&raw const ab), false);
            extension = JSArrayBuffer::extension(buf.op_arrow().op_arrow().op_arrow());
            rt::check!(
                IsTrackedYoung(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), extension),
                V8_Fatal,
                c"IsTrackedYoung(heap(), extension)"
            );
            TestWithHeapInternals::InvokeAtomicMinorGC(this as *mut TestWithHeapInternals);
            rt::check!(
                IsTrackedYoung(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), extension),
                V8_Fatal,
                c"IsTrackedYoung(heap(), extension)"
            );
            TestWithHeapInternals::InvokeAtomicMajorGC(this as *mut TestWithHeapInternals);
            rt::check!(
                IsTrackedOld(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), extension),
                V8_Fatal,
                c"IsTrackedOld(heap(), extension)"
            );
            TestWithHeapInternals::InvokeAtomicMinorGC(this as *mut TestWithHeapInternals);
            rt::check!(
                IsTrackedOld(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), extension),
                V8_Fatal,
                c"IsTrackedOld(heap(), extension)"
            );
        }
        TestWithHeapInternals::InvokeAtomicMinorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            IsTrackedOld(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), extension),
            V8_Fatal,
            c"IsTrackedOld(heap(), extension)"
        );
        TestWithHeapInternals::InvokeAtomicMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            !IsTracked_ArrayBufferExtension_ptr(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                extension
            ),
            V8_Fatal,
            c"!IsTracked(heap(), extension)"
        );
    }
}

pub static ArrayBufferSweeperTest_ArrayBuffer_ScavengeAndMC_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ArrayBufferSweeperTest_ArrayBuffer_ScavengeAndMC_Test_test_info_() {
    *ArrayBufferSweeperTest_ArrayBuffer_ScavengeAndMC_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_973d);
        string::ctor_0(t_1.p(), c"ArrayBufferSweeperTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ArrayBuffer_ScavengeAndMC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    117,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                117,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                117,
            ),
            unique_ptr_973d::release({
                *t_4.p() = make_unique_5a39();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ArrayBufferSweeperTest_ArrayBuffer_ScavengeAndMC_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTest_ArrayBuffer_Compaction_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTest_ArrayBuffer_Compaction_Test_vtable {
    pub destroy: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_Compaction_Test),
    pub delete: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_Compaction_Test),
    pub SetUp: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_Compaction_Test),
    pub TearDown: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_Compaction_Test),
    pub TestBody: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_Compaction_Test),
    pub Setup:
        unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_Compaction_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ArrayBufferSweeperTest_ArrayBuffer_Compaction_Test_VTABLE: rt::Const<(
    rt::VTable<ArrayBufferSweeperTest_ArrayBuffer_Compaction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayBufferSweeperTest_ArrayBuffer_Compaction_Test_vtable {
        destroy: ArrayBufferSweeperTest_ArrayBuffer_Compaction_Test::dtor,
        delete: |p0| unsafe {
            ArrayBufferSweeperTest_ArrayBuffer_Compaction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ArrayBufferSweeperTest_ArrayBuffer_Compaction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ArrayBufferSweeperTest_ArrayBuffer_Compaction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const ArrayBufferSweeperTest_ArrayBuffer_Compaction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).compact.to_bool() {
            return;
        }
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(&raw mut manual_gc_scope));
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).concurrent_array_buffer_sweeping, false);
        let isolate = WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        );
        AbandonCurrentlyFreeMemory(
            Heap::old_space(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)) as *mut PagedSpace
        );
        let mut ab1_global = Global_ArrayBuffer::new();
        let _ab1_global = rt::guard(&raw mut ab1_global);
        let mut page_before_gc = std::ptr::null_mut::<NormalPage>();
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let ab1 = ArrayBuffer::New_usize(isolate, 100, backing_store_initialization_mode::kZeroInitialized);
            let buf1 = Utils::OpenIndirectHandle_ArrayBuffer_ptr(Local_ArrayBuffer::op_deref(&raw const ab1), false);
            rt::check!(
                IsTracked(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), buf1.op_deref()),
                V8_Fatal,
                c"IsTracked(heap(), *buf1)"
            );
            TestWithHeapInternals::InvokeAtomicMajorGC(this as *mut TestWithHeapInternals);
            page_before_gc = NormalPage::FromHeapObject(buf1.op_deref().base);
            TestWithHeapInternals::ForceEvacuationCandidate(this as *mut TestWithHeapInternals, page_before_gc);
            rt::check!(
                IsTracked(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), buf1.op_deref()),
                V8_Fatal,
                c"IsTracked(heap(), *buf1)"
            );
            PersistentBase_ArrayBuffer::Reset_ArrayBuffer(&raw mut ab1_global.base, isolate, &raw const ab1);
        }
        {
            // We need to invoke GC without stack, otherwise no compaction is
            // performed.
            let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                &raw mut no_stack_scanning,
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            );
            let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
            TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        }
        {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let buf1 = Utils::OpenDirectHandle_ArrayBuffer_ptr(
                Local_ArrayBuffer::op_deref(&PersistentBase_ArrayBuffer::Get(&raw const ab1_global.base, isolate)),
                false,
            );
            let page_after_gc = NormalPage::FromHeapObject(buf1.op_deref().base);
            rt::check!(
                IsTracked(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), buf1.op_deref()),
                V8_Fatal,
                c"IsTracked(heap(), *buf1)"
            );
            let _cmp = CmpNEImpl_NormalPage_ptr_NormalPage_ptr(page_before_gc, page_after_gc);
            rt::check!(_cmp, V8_Fatal, c"page_before_gc != page_after_gc");
        }
    }
}

pub static ArrayBufferSweeperTest_ArrayBuffer_Compaction_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ArrayBufferSweeperTest_ArrayBuffer_Compaction_Test_test_info_() {
    *ArrayBufferSweeperTest_ArrayBuffer_Compaction_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c862);
        string::ctor_0(t_1.p(), c"ArrayBufferSweeperTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ArrayBuffer_Compaction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    146,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                146,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                146,
            ),
            unique_ptr_c862::release({
                *t_4.p() = __Cr_make_unique_4691_712_c4691();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ArrayBufferSweeperTest_ArrayBuffer_Compaction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTest_ArrayBuffer_UnregisterDuringSweep_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTest_ArrayBuffer_UnregisterDuringSweep_Test_vtable {
    pub destroy: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_UnregisterDuringSweep_Test),
    pub delete: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_UnregisterDuringSweep_Test),
    pub SetUp: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_UnregisterDuringSweep_Test),
    pub TearDown: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_UnregisterDuringSweep_Test),
    pub TestBody: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_UnregisterDuringSweep_Test),
    pub Setup: unsafe fn(
        *mut ArrayBufferSweeperTest_ArrayBuffer_UnregisterDuringSweep_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ArrayBufferSweeperTest_ArrayBuffer_UnregisterDuringSweep_Test_VTABLE: rt::Const<(
    rt::VTable<ArrayBufferSweeperTest_ArrayBuffer_UnregisterDuringSweep_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayBufferSweeperTest_ArrayBuffer_UnregisterDuringSweep_Test_vtable {
        destroy: ArrayBufferSweeperTest_ArrayBuffer_UnregisterDuringSweep_Test::dtor,
        delete: |p0| unsafe {
            ArrayBufferSweeperTest_ArrayBuffer_UnregisterDuringSweep_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ArrayBufferSweeperTest_ArrayBuffer_UnregisterDuringSweep_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ArrayBufferSweeperTest_ArrayBuffer_UnregisterDuringSweep_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const ArrayBufferSweeperTest_ArrayBuffer_UnregisterDuringSweep_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).concurrent_array_buffer_sweeping, false);
        let isolate = WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        );
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let ab = ArrayBuffer::New_usize(isolate, 100, backing_store_initialization_mode::kZeroInitialized);
            let buf = Utils::OpenDirectHandle_ArrayBuffer_ptr(Local_ArrayBuffer::op_deref(&raw const ab), false);
            {
                let _new_handle_scope = rt::scoped(HandleScope::new(isolate));
                // Allocate another buffer on the same page to force processing a
                // non-empty set of buffers in the last GC.
                let ab2 = ArrayBuffer::New_usize(isolate, 100, backing_store_initialization_mode::kZeroInitialized);
                let buf2 = Utils::OpenDirectHandle_ArrayBuffer_ptr(Local_ArrayBuffer::op_deref(&raw const ab2), false);
                rt::check!(
                    IsTracked(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), buf.op_deref()),
                    V8_Fatal,
                    c"IsTracked(heap(), *buf)"
                );
                TestWithHeapInternals::InvokeAtomicMinorGC(this as *mut TestWithHeapInternals);
                rt::check!(
                    IsTracked(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), buf.op_deref()),
                    V8_Fatal,
                    c"IsTracked(heap(), *buf)"
                );
                TestWithHeapInternals::InvokeAtomicMinorGC(this as *mut TestWithHeapInternals);
                rt::check!(
                    IsTracked(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), buf.op_deref()),
                    V8_Fatal,
                    c"IsTracked(heap(), *buf)"
                );
                rt::check!(
                    IsTracked(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), buf2.op_deref()),
                    V8_Fatal,
                    c"IsTracked(heap(), *buf2)"
                );
            }
            TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
            // |Detach| will cause the buffer to be |Unregister|ed. Without
            // barriers and proper synchronization this will trigger a data race on
            // TSAN.
            ArrayBuffer::Detach_Local_Value(
                Local_ArrayBuffer::op_arrow(&raw const ab),
                Local_Value::new_String_(Local_String_::new()),
            )
            .Check();
        }
    }
}

pub static ArrayBufferSweeperTest_ArrayBuffer_UnregisterDuringSweep_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ArrayBufferSweeperTest_ArrayBuffer_UnregisterDuringSweep_Test_test_info_() {
    *ArrayBufferSweeperTest_ArrayBuffer_UnregisterDuringSweep_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4192);
        string::ctor_0(t_1.p(), c"ArrayBufferSweeperTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ArrayBuffer_UnregisterDuringSweep".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    187,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                187,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                187,
            ),
            unique_ptr_4192::release({
                *t_4.p() = make_unique_360e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ArrayBufferSweeperTest_ArrayBuffer_UnregisterDuringSweep_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTest_ArrayBuffer_SemiSpaceCopyThenPagePromotion_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTest_ArrayBuffer_SemiSpaceCopyThenPagePromotion_Test_vtable {
    pub destroy: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_SemiSpaceCopyThenPagePromotion_Test),
    pub delete: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_SemiSpaceCopyThenPagePromotion_Test),
    pub SetUp: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_SemiSpaceCopyThenPagePromotion_Test),
    pub TearDown: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_SemiSpaceCopyThenPagePromotion_Test),
    pub TestBody: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_SemiSpaceCopyThenPagePromotion_Test),
    pub Setup: unsafe fn(
        *mut ArrayBufferSweeperTest_ArrayBuffer_SemiSpaceCopyThenPagePromotion_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ArrayBufferSweeperTest_ArrayBuffer_SemiSpaceCopyThenPagePromotion_Test_VTABLE: rt::Const<(
    rt::VTable<ArrayBufferSweeperTest_ArrayBuffer_SemiSpaceCopyThenPagePromotion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayBufferSweeperTest_ArrayBuffer_SemiSpaceCopyThenPagePromotion_Test_vtable {
        destroy: ArrayBufferSweeperTest_ArrayBuffer_SemiSpaceCopyThenPagePromotion_Test::dtor,
        delete: |p0| unsafe {
            ArrayBufferSweeperTest_ArrayBuffer_SemiSpaceCopyThenPagePromotion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ArrayBufferSweeperTest_ArrayBuffer_SemiSpaceCopyThenPagePromotion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ArrayBufferSweeperTest_ArrayBuffer_SemiSpaceCopyThenPagePromotion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const ArrayBufferSweeperTest_ArrayBuffer_SemiSpaceCopyThenPagePromotion_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        if (*v8_flags.p()).minor_ms.to_bool() {
            return;
        }
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).concurrent_array_buffer_sweeping, false);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).scavenger_precise_object_pinning, false);
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        // The test verifies that the marking state is preserved across semispace
        // copy.
        let isolate = WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        );
        TestWithHeapInternals::SealCurrentObjects(this as *mut TestWithHeapInternals);
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let root = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                    as *mut FactoryBase_Factory,
                1,
                allocation_type::kOld,
                AllocationHint::new(),
            ));
            {
                let _new_handle_scope = rt::scoped(HandleScope::new(isolate));
                let ab = ArrayBuffer::New_usize(isolate, 100, backing_store_initialization_mode::kZeroInitialized);
                let buf = Utils::OpenDirectHandle_ArrayBuffer_ptr(Local_ArrayBuffer::op_deref(&raw const ab), false);
                TaggedArrayBase_FixedArray_Object::set(
                    root.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    0,
                    Tagged_Object::new_TaggedImpl_1_usize(buf.op_deref().base.base),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
                MutablePage::MarkNeverEvacuate(MutablePage::FromHeapObject(
                    WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
                    buf.op_deref().base,
                ));
            }
            let mut handles = vector_Handle_FixedArray::new();
            let _handles = rt::guard(&raw mut handles);
            // Make the whole page transition from new->old, getting the buffers
            // processed in the sweeper (relying on marking information) instead of
            // processing during newspace evacuation.
            TestWithHeapInternals::FillCurrentPage(
                this as *mut TestWithHeapInternals,
                Heap::new_space(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)),
                &raw mut handles,
            );
            rt::check!(
                IsTracked(
                    TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                    Cast_JSArrayBuffer_Object_Tagged(
                        TaggedArrayBase_FixedArray_Object::get(
                            root.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                            0
                        ),
                        SourceLocation::CurrentIfDebug()
                    )
                ),
                V8_Fatal,
                c"IsTracked(heap(), Cast<JSArrayBuffer>(root->get(0)))"
            );
            {
                // CSS prevent semi space copying in Scavenger.
                let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
                DisableConservativeStackScanningScopeForTesting::ctor(
                    &raw mut no_stack_scanning,
                    TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                );
                let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
                TestWithHeapInternals::InvokeAtomicMinorGC(this as *mut TestWithHeapInternals);
            }
            TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, true);
            TestWithHeapInternals::InvokeAtomicMajorGC(this as *mut TestWithHeapInternals);
            rt::check!(
                IsTracked(
                    TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                    Cast_JSArrayBuffer_Object_Tagged(
                        TaggedArrayBase_FixedArray_Object::get(
                            root.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                            0
                        ),
                        SourceLocation::CurrentIfDebug()
                    )
                ),
                V8_Fatal,
                c"IsTracked(heap(), Cast<JSArrayBuffer>(root->get(0)))"
            );
        }
    }
}

pub static ArrayBufferSweeperTest_ArrayBuffer_SemiSpaceCopyThenPagePromotion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ArrayBufferSweeperTest_ArrayBuffer_SemiSpaceCopyThenPagePromotion_Test_test_info_() {
    *ArrayBufferSweeperTest_ArrayBuffer_SemiSpaceCopyThenPagePromotion_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_085a_a085a);
        string::ctor_0(t_1.p(), c"ArrayBufferSweeperTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ArrayBuffer_SemiSpaceCopyThenPagePromotion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    231,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                231,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                231,
            ),
            __Cr_unique_ptr_085a_a085a::release({
                *t_4.p() = make_unique_f3e2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ArrayBufferSweeperTest_ArrayBuffer_SemiSpaceCopyThenPagePromotion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTest_ArrayBuffer_PagePromotion_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTest_ArrayBuffer_PagePromotion_Test_vtable {
    pub destroy: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_PagePromotion_Test),
    pub delete: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_PagePromotion_Test),
    pub SetUp: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_PagePromotion_Test),
    pub TearDown: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_PagePromotion_Test),
    pub TestBody: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_PagePromotion_Test),
    pub Setup: unsafe fn(
        *mut ArrayBufferSweeperTest_ArrayBuffer_PagePromotion_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ArrayBufferSweeperTest_ArrayBuffer_PagePromotion_Test_VTABLE: rt::Const<(
    rt::VTable<ArrayBufferSweeperTest_ArrayBuffer_PagePromotion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayBufferSweeperTest_ArrayBuffer_PagePromotion_Test_vtable {
        destroy: ArrayBufferSweeperTest_ArrayBuffer_PagePromotion_Test::dtor,
        delete: |p0| unsafe {
            ArrayBufferSweeperTest_ArrayBuffer_PagePromotion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ArrayBufferSweeperTest_ArrayBuffer_PagePromotion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ArrayBufferSweeperTest_ArrayBuffer_PagePromotion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const ArrayBufferSweeperTest_ArrayBuffer_PagePromotion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() || FlagValues::single_generation.to_bool() {
            return;
        }
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).concurrent_array_buffer_sweeping, false);
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        // The test verifies that the marking state is preserved across semispace
        // copy.
        let isolate = WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        );
        TestWithHeapInternals::SealCurrentObjects(this as *mut TestWithHeapInternals);
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let root = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                    as *mut FactoryBase_Factory,
                1,
                allocation_type::kOld,
                AllocationHint::new(),
            ));
            let mut extension = std::ptr::null_mut::<ArrayBufferExtension>();
            {
                let _new_handle_scope = rt::scoped(HandleScope::new(isolate));
                let ab = ArrayBuffer::New_usize(isolate, 100, backing_store_initialization_mode::kZeroInitialized);
                let buf = Utils::OpenDirectHandle_ArrayBuffer_ptr(Local_ArrayBuffer::op_deref(&raw const ab), false);
                extension = JSArrayBuffer::extension(buf.op_arrow().op_arrow().op_arrow());
                TaggedArrayBase_FixedArray_Object::set(
                    root.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    0,
                    Tagged_Object::new_TaggedImpl_1_usize(buf.op_deref().base.base),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
            }
            let mut handles = vector_Handle_FixedArray::new();
            let _handles = rt::guard(&raw mut handles);
            // Create live objects on page such that the whole page gets promoted
            TestWithHeapInternals::FillCurrentPage(
                this as *mut TestWithHeapInternals,
                Heap::new_space(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)),
                &raw mut handles,
            );
            rt::check!(
                IsTrackedYoung(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), extension),
                V8_Fatal,
                c"IsTrackedYoung(heap(), extension)"
            );
            TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, true);
            TestWithHeapInternals::InvokeAtomicMajorGC(this as *mut TestWithHeapInternals);
            rt::check!(
                IsTrackedOld(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), extension),
                V8_Fatal,
                c"IsTrackedOld(heap(), extension)"
            );
        }
    }
}

pub static ArrayBufferSweeperTest_ArrayBuffer_PagePromotion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ArrayBufferSweeperTest_ArrayBuffer_PagePromotion_Test_test_info_() {
    *ArrayBufferSweeperTest_ArrayBuffer_PagePromotion_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_60b9);
        string::ctor_0(t_1.p(), c"ArrayBufferSweeperTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ArrayBuffer_PagePromotion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    270,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                270,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                270,
            ),
            unique_ptr_60b9::release({
                *t_4.p() = make_unique_fa84();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ArrayBufferSweeperTest_ArrayBuffer_PagePromotion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperUninitializedTest_ArrayBuffer_SemiSpaceCopyMultipleTasks_Test {
    pub base: ArrayBufferSweeperUninitializedTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperUninitializedTest_ArrayBuffer_SemiSpaceCopyMultipleTasks_Test_vtable {
    pub destroy: unsafe fn(*mut ArrayBufferSweeperUninitializedTest_ArrayBuffer_SemiSpaceCopyMultipleTasks_Test),
    pub delete: unsafe fn(*mut ArrayBufferSweeperUninitializedTest_ArrayBuffer_SemiSpaceCopyMultipleTasks_Test),
    pub SetUp: unsafe fn(*mut ArrayBufferSweeperUninitializedTest_ArrayBuffer_SemiSpaceCopyMultipleTasks_Test),
    pub TearDown: unsafe fn(*mut ArrayBufferSweeperUninitializedTest_ArrayBuffer_SemiSpaceCopyMultipleTasks_Test),
    pub TestBody: unsafe fn(*mut ArrayBufferSweeperUninitializedTest_ArrayBuffer_SemiSpaceCopyMultipleTasks_Test),
    pub Setup: unsafe fn(
        *mut ArrayBufferSweeperUninitializedTest_ArrayBuffer_SemiSpaceCopyMultipleTasks_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ArrayBufferSweeperUninitializedTest_ArrayBuffer_SemiSpaceCopyMultipleTasks_Test_VTABLE: rt::Const<(
    rt::VTable<ArrayBufferSweeperUninitializedTest_ArrayBuffer_SemiSpaceCopyMultipleTasks_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayBufferSweeperUninitializedTest_ArrayBuffer_SemiSpaceCopyMultipleTasks_Test_vtable {
        destroy: ArrayBufferSweeperUninitializedTest_ArrayBuffer_SemiSpaceCopyMultipleTasks_Test::dtor,
        delete: |p0| unsafe {
            ArrayBufferSweeperUninitializedTest_ArrayBuffer_SemiSpaceCopyMultipleTasks_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ArrayBufferSweeperUninitializedTest_ArrayBuffer_SemiSpaceCopyMultipleTasks_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ArrayBufferSweeperUninitializedTest_ArrayBuffer_SemiSpaceCopyMultipleTasks_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ArrayBufferSweeperUninitializedTest::ctor(this as *mut ArrayBufferSweeperUninitializedTest);
        *(this as *mut *const rt::Table) =
            &raw const ArrayBufferSweeperUninitializedTest_ArrayBuffer_SemiSpaceCopyMultipleTasks_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).optimize_for_size.to_bool() || FlagValues::single_generation.to_bool() {
            return;
        }
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(&raw mut manual_gc_scope, std::ptr::null_mut::<Isolate>());
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        // Test allocates JSArrayBuffer on different pages before triggering a
        // full GC that performs the semispace copy. If parallelized, this test
        // ensures proper synchronization in TSAN configurations.
        FlagValue_usize::Set(
            &raw mut (*v8_flags.p()).min_semi_space_size,
            (2 * NormalPage::kPageSize / MB).max(1) as usize,
        );
        rt::large!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        let mut allocator = unique_ptr_Allocator::new_default_delete_Allocator_0_Allocator_ptr(
            ArrayBuffer_Allocator::NewDefaultAllocator(),
        );
        let _allocator = rt::guard(&raw mut allocator);
        (*create_params).array_buffer_allocator = allocator.get();
        let isolate = crate::include::v8_isolate::Isolate::New(create_params);
        let i_isolate = isolate as *mut Isolate;
        {
            let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let context = Context::New(
                isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal_ObjectTemplate::new(),
                MaybeLocal_Value::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            let mut context_scope = rt::room!(Context_Scope);
            Context_Scope::ctor(&raw mut context_scope, context);
            let _context_scope = rt::guard(&raw mut context_scope);
            let heap = Isolate::heap(i_isolate);
            // Ensure heap is in a clean state.
            InvokeMajorGC(i_isolate);
            InvokeMajorGC(i_isolate);
            let ab1 = ArrayBuffer::New_usize(isolate, 100, backing_store_initialization_mode::kZeroInitialized);
            let buf1 = Utils::OpenDirectHandle_ArrayBuffer_ptr(Local_ArrayBuffer::op_deref(&raw const ab1), false);
            HeapInternalsBase::FillCurrentPage(
                this as *mut HeapInternalsBase,
                Heap::new_space(heap),
                std::ptr::null_mut::<vector_Handle_FixedArray>(),
            );
            let ab2 = ArrayBuffer::New_usize(isolate, 100, backing_store_initialization_mode::kZeroInitialized);
            let buf2 = Utils::OpenDirectHandle_ArrayBuffer_ptr(Local_ArrayBuffer::op_deref(&raw const ab2), false);
            let _cmp = CmpNEImpl_NormalPage_ptr_NormalPage_ptr(
                NormalPage::FromHeapObject(buf1.op_deref().base),
                NormalPage::FromHeapObject(buf2.op_deref().base),
            );
            rt::check!(_cmp, V8_Fatal, c"NormalPage::FromHeapObject(*buf1) != NormalPage::FromHeapObject(*buf2)");
            InvokeAtomicMajorGC(i_isolate);
        }
        crate::include::v8_isolate::Isolate::Dispose(isolate);
    }
}

pub static ArrayBufferSweeperUninitializedTest_ArrayBuffer_SemiSpaceCopyMultipleTasks_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_ArrayBufferSweeperUninitializedTest_ArrayBuffer_SemiSpaceCopyMultipleTasks_Test_test_info_() {
    *ArrayBufferSweeperUninitializedTest_ArrayBuffer_SemiSpaceCopyMultipleTasks_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6d5c);
        string::ctor_0(t_1.p(), c"ArrayBufferSweeperUninitializedTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ArrayBuffer_SemiSpaceCopyMultipleTasks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    303,
                );
                t_2.live()
            },
            GetTypeId_0b55(),
            SuiteApiResolver_d705::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                303,
            ),
            SuiteApiResolver_d705::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                303,
            ),
            unique_ptr_6d5c::release({
                *t_4.p() = make_unique_7ad7();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ArrayBufferSweeperUninitializedTest_ArrayBuffer_SemiSpaceCopyMultipleTasks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ArrayBufferSweeperUninitializedTest::dtor(this as *mut ArrayBufferSweeperUninitializedTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreases_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreases_Test_vtable {
    pub destroy: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreases_Test),
    pub delete: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreases_Test),
    pub SetUp: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreases_Test),
    pub TearDown: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreases_Test),
    pub TestBody: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreases_Test),
    pub Setup: unsafe fn(
        *mut ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreases_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreases_Test_VTABLE: rt::Const<(
    rt::VTable<ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreases_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreases_Test_vtable {
        destroy: ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreases_Test::dtor,
        delete: |p0| unsafe {
            ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreases_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreases_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreases_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreases_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        let isolate = WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        );
        let backing_store_before = ArrayBufferSweeper::BytesForTesting(Heap::array_buffer_sweeper(
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        ));
        {
            let kArraybufferSize: usize = 117;
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let ab =
                ArrayBuffer::New_usize(isolate, kArraybufferSize, backing_store_initialization_mode::kZeroInitialized);
            let backing_store_after = ArrayBufferSweeper::BytesForTesting(Heap::array_buffer_sweeper(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            ));
            let _cmp = CmpEQImpl_usize_usize(kArraybufferSize, backing_store_after.wrapping_sub(backing_store_before));
            rt::check!(_cmp, V8_Fatal, c"kArraybufferSize == backing_store_after - backing_store_before");
        }
    }
}

pub static ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreases_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreases_Test_test_info_() {
    *ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreases_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fd37);
        string::ctor_0(t_1.p(), c"ArrayBufferSweeperTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ArrayBuffer_ExternalBackingStoreSizeIncreases".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    339,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                339,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                339,
            ),
            unique_ptr_fd37::release({
                *t_4.p() = make_unique_3945();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreases_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeDecreases_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeDecreases_Test_vtable {
    pub destroy: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeDecreases_Test),
    pub delete: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeDecreases_Test),
    pub SetUp: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeDecreases_Test),
    pub TearDown: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeDecreases_Test),
    pub TestBody: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeDecreases_Test),
    pub Setup: unsafe fn(
        *mut ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeDecreases_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeDecreases_Test_VTABLE: rt::Const<(
    rt::VTable<ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeDecreases_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeDecreases_Test_vtable {
        destroy: ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeDecreases_Test::dtor,
        delete: |p0| unsafe {
            ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeDecreases_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeDecreases_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeDecreases_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeDecreases_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).concurrent_array_buffer_sweeping, false);
        let isolate = WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        );
        let backing_store_before = ArrayBufferSweeper::BytesForTesting(Heap::array_buffer_sweeper(
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        ));
        {
            let kArraybufferSize: usize = 117;
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let ab =
                ArrayBuffer::New_usize(isolate, kArraybufferSize, backing_store_initialization_mode::kZeroInitialized);
        }
        let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            &raw mut no_stack_scanning,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        );
        let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
        TestWithHeapInternals::InvokeAtomicMajorGC(this as *mut TestWithHeapInternals);
        let backing_store_after = ArrayBufferSweeper::BytesForTesting(Heap::array_buffer_sweeper(
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        ));
        let _cmp = CmpEQImpl_u32_usize(0, backing_store_after.wrapping_sub(backing_store_before));
        rt::check!(_cmp, V8_Fatal, c"0u == backing_store_after - backing_store_before");
    }
}

pub static ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeDecreases_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeDecreases_Test_test_info_() {
    *ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeDecreases_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4b26);
        string::ctor_0(t_1.p(), c"ArrayBufferSweeperTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ArrayBuffer_ExternalBackingStoreSizeDecreases".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    356,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                356,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                356,
            ),
            unique_ptr_4b26::release({
                *t_4.p() = make_unique_0401();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeDecreases_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreasesMarkCompact_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreasesMarkCompact_Test_vtable {
    pub destroy: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreasesMarkCompact_Test),
    pub delete: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreasesMarkCompact_Test),
    pub SetUp: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreasesMarkCompact_Test),
    pub TearDown: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreasesMarkCompact_Test),
    pub TestBody: unsafe fn(*mut ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreasesMarkCompact_Test),
    pub Setup: unsafe fn(
        *mut ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreasesMarkCompact_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreasesMarkCompact_Test_VTABLE: rt::Const<(
    rt::VTable<ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreasesMarkCompact_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreasesMarkCompact_Test_vtable {
        destroy: ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreasesMarkCompact_Test::dtor,
        delete: |p0| unsafe {
            ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreasesMarkCompact_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreasesMarkCompact_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreasesMarkCompact_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreasesMarkCompact_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).compact.to_bool() {
            return;
        }
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(&raw mut manual_gc_scope));
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).concurrent_array_buffer_sweeping, false);
        let isolate = WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        );
        AbandonCurrentlyFreeMemory(
            Heap::old_space(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)) as *mut PagedSpace
        );
        // We need to invoke GC without stack, otherwise some objects may survive.
        let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            &raw mut no_stack_scanning,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        );
        let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
        let backing_store_before = ArrayBufferSweeper::BytesForTesting(Heap::array_buffer_sweeper(
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        ));
        let kArraybufferSize: usize = 117;
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let ab1 =
                ArrayBuffer::New_usize(isolate, kArraybufferSize, backing_store_initialization_mode::kZeroInitialized);
            let buf1 = Utils::OpenIndirectHandle_ArrayBuffer_ptr(Local_ArrayBuffer::op_deref(&raw const ab1), false);
            rt::check!(
                IsTracked(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), buf1.op_deref()),
                V8_Fatal,
                c"IsTracked(heap(), *buf1)"
            );
            TestWithHeapInternals::InvokeAtomicMajorGC(this as *mut TestWithHeapInternals);
            let page_before_gc = NormalPage::FromHeapObject(buf1.op_deref().base);
            TestWithHeapInternals::ForceEvacuationCandidate(this as *mut TestWithHeapInternals, page_before_gc);
            rt::check!(
                IsTracked(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), buf1.op_deref()),
                V8_Fatal,
                c"IsTracked(heap(), *buf1)"
            );
            TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
            let backing_store_after = ArrayBufferSweeper::BytesForTesting(Heap::array_buffer_sweeper(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            ));
            let _cmp = CmpEQImpl_usize_usize(kArraybufferSize, backing_store_after.wrapping_sub(backing_store_before));
            rt::check!(_cmp, V8_Fatal, c"kArraybufferSize == backing_store_after - backing_store_before");
        }
        TestWithHeapInternals::InvokeAtomicMajorGC(this as *mut TestWithHeapInternals);
        let backing_store_after = ArrayBufferSweeper::BytesForTesting(Heap::array_buffer_sweeper(
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        ));
        let _cmp = CmpEQImpl_u32_usize(0, backing_store_after.wrapping_sub(backing_store_before));
        rt::check!(_cmp, V8_Fatal, c"0u == backing_store_after - backing_store_before");
    }
}

pub static ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreasesMarkCompact_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreasesMarkCompact_Test_test_info_() {
    *ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreasesMarkCompact_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_18f0_318f0);
        string::ctor_0(t_1.p(), c"ArrayBufferSweeperTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ArrayBuffer_ExternalBackingStoreSizeIncreasesMarkCompact".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    377,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                377,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(),
                377,
            ),
            __Cr_unique_ptr_18f0_318f0::release({
                *t_4.p() = make_unique_dd72();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ArrayBufferSweeperTest_ArrayBuffer_ExternalBackingStoreSizeIncreasesMarkCompact_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}
