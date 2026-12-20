// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/external-string-tracker-unittest.cc

use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_primitive::{
    String_, String__ExternalOneByteStringResource, String__ExternalStringResourceBase,
    String__ExternalStringResourceBase_SharedMemoryUsageRecorder, new_string_type,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_0843, unique_ptr_0f51, unique_ptr_12f4, unique_ptr_5e95, unique_ptr_bb39,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::Utils;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::heap::factory::Factory;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::PagedSpace;
use crate::src::objects::heap_object::{IsExternalString_Tagged_HeapObject, IsInternalizedString_Tagged_HeapObject};
use crate::src::utils::allocation::{StrDup, internal_DeleteArray_T_63_a7703};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithHeapInternalsAndContext;
use crate::test_::unittests::heap::heap_utils::{
    AbandonCurrentlyFreeMemory, ManualEvacuationCandidatesSelectionScope, ManualGCScope, TestWithHeapInternals,
};
use crate::test_::unittests::test_utils::{
    WithContextMixin, WithIsolateMixin_WithCppHeap_TestWithPlatform, WithIsolateScopeMixin,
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

/// Adapted from cctest/test-api.cc
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestOneByteResource {
    pub base: String__ExternalOneByteStringResource,
    pub orig_data_: *const i8,
    pub data_: *const i8,
    pub length_: usize,
    pub counter_: *mut i32,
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
    pub unsafe fn new(data: *const i8, counter: *mut i32, offset: usize) -> Self {
        let mut this = Self {
            base: String__ExternalOneByteStringResource::new(),
            orig_data_: data,
            data_: data.add(offset),
            length_: rt::strlen(data).wrapping_sub(offset),
            counter_: counter,
        };
        this.base.base.vptr = &raw const TestOneByteResource_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const TestOneByteResource_VTABLE.0.0.slots as *const rt::Table;
        internal_DeleteArray_T_63_a7703::<i8>((*this).orig_data_);
        if !(*this).counter_.is_null() {
            *(*this).counter_ = (*(*this).counter_).wrapping_add(1);
        }
        String__ExternalOneByteStringResource::dtor(this as *mut String__ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { (*this).data_ }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreases_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreases_Test_vtable {
    pub destroy: unsafe fn(*mut ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreases_Test),
    pub delete: unsafe fn(*mut ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreases_Test),
    pub SetUp: unsafe fn(*mut ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreases_Test),
    pub TearDown: unsafe fn(*mut ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreases_Test),
    pub TestBody: unsafe fn(*mut ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreases_Test),
    pub Setup: unsafe fn(
        *mut ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreases_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreases_Test_VTABLE: rt::Const<(
    rt::VTable<ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreases_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreases_Test_vtable {
        destroy: ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreases_Test::dtor,
        delete: |p0| unsafe {
            ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreases_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreases_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreases_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreases_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        );
        let heap = TestWithHeapInternals::heap(this as *const TestWithHeapInternals);
        let backing_store_before = Heap::GetExternalStrinBytesForTesting(heap);
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let es = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewExternalOneByte(
                isolate,
                rt::new_at(
                    rt::operator_new(size_of::<TestOneByteResource>()) as *mut TestOneByteResource,
                    TestOneByteResource::new(StrDup(c"tests are great!".as_ptr()), std::ptr::null_mut::<i32>(), 0),
                ) as *mut String__ExternalOneByteStringResource,
            ));
            let backing_store_after = Heap::GetExternalStrinBytesForTesting(heap);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(es->Length())".as_ptr(),
                    c"backing_store_after - backing_store_before".as_ptr(),
                    &(String_::Length(Local::<String_>::op_arrow(&raw const es)) as usize),
                    &backing_store_after.wrapping_sub(backing_store_before),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_2, Message);
                        rt::temp!(t_4, AssertHelper);
                        Message::ctor(t_2.p());
                        let a_3 = t_2.live() as *const Message;
                        AssertHelper::ctor(
                            t_4.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(),
                            72,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_4.live(), a_3);
                    }
                }
            }
        }
    }
}

pub static ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreases_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreases_Test_test_info_() {
    *ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreases_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0f51);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ExternalStringTrackerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"ExternalString_ExternalBackingStoreSizeIncreases".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 55);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(), 55), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(), 55), unique_ptr_0f51::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreases_Test>>(TestFactoryImpl::<ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreases_Test>::internal_new_b2ff8());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreases_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeDecreases_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeDecreases_Test_vtable {
    pub destroy: unsafe fn(*mut ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeDecreases_Test),
    pub delete: unsafe fn(*mut ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeDecreases_Test),
    pub SetUp: unsafe fn(*mut ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeDecreases_Test),
    pub TearDown: unsafe fn(*mut ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeDecreases_Test),
    pub TestBody: unsafe fn(*mut ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeDecreases_Test),
    pub Setup: unsafe fn(
        *mut ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeDecreases_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeDecreases_Test_VTABLE: rt::Const<(
    rt::VTable<ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeDecreases_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeDecreases_Test_vtable {
        destroy: ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeDecreases_Test::dtor,
        delete: |p0| unsafe {
            ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeDecreases_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeDecreases_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeDecreases_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeDecreases_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let isolate = WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        );
        let heap = TestWithHeapInternals::heap(this as *const TestWithHeapInternals);
        let backing_store_before = Heap::GetExternalStrinBytesForTesting(heap);
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewExternalOneByte(
                isolate,
                rt::new_at(
                    rt::operator_new(size_of::<TestOneByteResource>()) as *mut TestOneByteResource,
                    TestOneByteResource::new(StrDup(c"tests are great!".as_ptr()), std::ptr::null_mut::<i32>(), 0),
                ) as *mut String__ExternalOneByteStringResource,
            ));
        }
        {
            // We need to invoke GC without stack, otherwise some objects may not be
            // reclaimed because of conservative stack scanning.
            rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(no_stack_scanning, heap);
            let _no_stack_scanning = rt::guard(no_stack_scanning);
            TestWithHeapInternals::InvokeAtomicMajorGC(this as *mut TestWithHeapInternals);
        }
        let backing_store_after = Heap::GetExternalStrinBytesForTesting(heap);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"backing_store_after".as_ptr(),
                c"backing_store_before".as_ptr(),
                &raw const backing_store_after,
                &raw const backing_store_before,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
    }
}

pub static ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeDecreases_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeDecreases_Test_test_info_() {
    *ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeDecreases_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0843);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ExternalStringTrackerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"ExternalString_ExternalBackingStoreSizeDecreases".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 77);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(), 77), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(), 77), unique_ptr_0843::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeDecreases_Test>>(TestFactoryImpl::<ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeDecreases_Test>::internal_new_e40d3());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeDecreases_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesMarkCompact_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesMarkCompact_Test_vtable {
    pub destroy:
        unsafe fn(*mut ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesMarkCompact_Test),
    pub delete:
        unsafe fn(*mut ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesMarkCompact_Test),
    pub SetUp:
        unsafe fn(*mut ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesMarkCompact_Test),
    pub TearDown:
        unsafe fn(*mut ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesMarkCompact_Test),
    pub TestBody:
        unsafe fn(*mut ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesMarkCompact_Test),
    pub Setup: unsafe fn(
        *mut ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesMarkCompact_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesMarkCompact_Test_VTABLE:
    rt::Const<(
        rt::VTable<ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesMarkCompact_Test_vtable>,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesMarkCompact_Test_vtable {
        destroy: ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesMarkCompact_Test::dtor,
        delete: |p0| unsafe {
            ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesMarkCompact_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesMarkCompact_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesMarkCompact_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesMarkCompact_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).compact.to_bool() {
            return;
        }
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
        let isolate = WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        );
        let heap = TestWithHeapInternals::heap(this as *const TestWithHeapInternals);
        AbandonCurrentlyFreeMemory(Heap::old_space(heap) as *mut PagedSpace);
        let backing_store_before = Heap::GetExternalStrinBytesForTesting(heap);
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let es = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewExternalOneByte(
                isolate,
                rt::new_at(
                    rt::operator_new(size_of::<TestOneByteResource>()) as *mut TestOneByteResource,
                    TestOneByteResource::new(StrDup(c"tests are great!".as_ptr()), std::ptr::null_mut::<i32>(), 0),
                ) as *mut String__ExternalOneByteStringResource,
            ));
            let esh = Utils::OpenDirectHandle_String__ptr(Local::<String_>::op_deref(&raw const es), false);
            let page_before_gc = NormalPage::FromHeapObject(esh.internal_op_deref_const_6bcd5().base);
            TestWithHeapInternals::ForceEvacuationCandidate(this as *mut TestWithHeapInternals, page_before_gc);
            TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
            let backing_store_after = Heap::GetExternalStrinBytesForTesting(heap);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(es->Length())".as_ptr(),
                    c"backing_store_after - backing_store_before".as_ptr(),
                    &(String_::Length(Local::<String_>::op_arrow(&raw const es)) as usize),
                    &backing_store_after.wrapping_sub(backing_store_before),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_2, Message);
                        rt::temp!(t_4, AssertHelper);
                        Message::ctor(t_2.p());
                        let a_3 = t_2.live() as *const Message;
                        AssertHelper::ctor(
                            t_4.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(),
                            131,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_4.live(), a_3);
                    }
                }
            }
        }
        {
            // We need to invoke GC without stack, otherwise some objects may not be
            // reclaimed because of conservative stack scanning.
            rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(no_stack_scanning, heap);
            let _no_stack_scanning = rt::guard(no_stack_scanning);
            TestWithHeapInternals::InvokeAtomicMajorGC(this as *mut TestWithHeapInternals);
        }
        let backing_store_after = Heap::GetExternalStrinBytesForTesting(heap);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"backing_store_after - backing_store_before".as_ptr(),
                &0,
                &backing_store_after.wrapping_sub(backing_store_before),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(),
                        142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesMarkCompact_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesMarkCompact_Test_test_info_()
 {
    *ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesMarkCompact_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_12f4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ExternalStringTrackerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"ExternalString_ExternalBackingStoreSizeIncreasesMarkCompact".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 105);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(), 105), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(), 105), unique_ptr_12f4::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesMarkCompact_Test>>(TestFactoryImpl::<ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesMarkCompact_Test>::internal_new_fa145());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesMarkCompact_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesAfterExternalization_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesAfterExternalization_Test_vtable {
    pub destroy: unsafe fn(
        *mut ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesAfterExternalization_Test,
    ),
    pub delete: unsafe fn(
        *mut ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesAfterExternalization_Test,
    ),
    pub SetUp: unsafe fn(
        *mut ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesAfterExternalization_Test,
    ),
    pub TearDown: unsafe fn(
        *mut ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesAfterExternalization_Test,
    ),
    pub TestBody: unsafe fn(
        *mut ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesAfterExternalization_Test,
    ),
    pub Setup: unsafe fn(
        *mut ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesAfterExternalization_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesAfterExternalization_Test_VTABLE: rt::Const<(rt::VTable<ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesAfterExternalization_Test_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesAfterExternalization_Test_vtable { destroy: ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesAfterExternalization_Test::dtor, delete: |p0| unsafe {
        ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesAfterExternalization_Test::dtor(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) }, TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) }, TestBody: ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesAfterExternalization_Test::TestBody, Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) } } },
));

impl ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesAfterExternalization_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) = &raw const ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesAfterExternalization_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let isolate = WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        );
        let heap = TestWithHeapInternals::heap(this as *const TestWithHeapInternals);
        let backing_store_before = Heap::GetExternalStrinBytesForTesting(heap);
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            // Allocate normal string in the new gen.
            let str_ = String_::NewFromUtf8Literal_i8_array_ref::<17, 17>(
                isolate,
                c"tests are great!".as_ptr() as *const [i8; 17],
                new_string_type::kNormal,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"heap->GetExternalStrinBytesForTesting()".as_ptr(),
                    c"backing_store_before".as_ptr(),
                    &Heap::GetExternalStrinBytesForTesting(heap),
                    &raw const backing_store_before,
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
                            c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(),
                            160,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            // Trigger full GC so that the newly allocated string moves to old gen.
            TestWithHeapInternals::InvokeAtomicMajorGC(this as *mut TestWithHeapInternals);
            let success = String_::MakeExternal_Isolate_ptr_ExternalOneByteStringResource_ptr(
                Local::<String_>::op_arrow(&raw const str_),
                isolate,
                rt::new_at(
                    rt::operator_new(size_of::<TestOneByteResource>()) as *mut TestOneByteResource,
                    TestOneByteResource::new(StrDup(c"tests are great!".as_ptr()), std::ptr::null_mut::<i32>(), 0),
                ) as *mut String__ExternalOneByteStringResource,
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(success),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, basic_string<i8>);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            167,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"success".as_ptr(),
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
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(str->Length())".as_ptr(),
                    c"heap->GetExternalStrinBytesForTesting() - backing_store_before".as_ptr(),
                    &(String_::Length(Local::<String_>::op_arrow(&raw const str_)) as usize),
                    &Heap::GetExternalStrinBytesForTesting(heap).wrapping_sub(backing_store_before),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor(
                            t_11.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(),
                            170,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                }
            }
        }
        {
            // We need to invoke GC without stack, otherwise some objects may not be
            // reclaimed because of conservative stack scanning.
            rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(no_stack_scanning, heap);
            let _no_stack_scanning = rt::guard(no_stack_scanning);
            TestWithHeapInternals::InvokeAtomicMajorGC(this as *mut TestWithHeapInternals);
        }
        let backing_store_after = Heap::GetExternalStrinBytesForTesting(heap);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"backing_store_after".as_ptr(),
                c"backing_store_before".as_ptr(),
                &raw const backing_store_after,
                &raw const backing_store_before,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(),
                        181,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }
}

pub static ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesAfterExternalization_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesAfterExternalization_Test_test_info_()
 {
    *ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesAfterExternalization_Test_test_info_
        .start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5e95);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ExternalStringTrackerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"ExternalString_ExternalBackingStoreSizeIncreasesAfterExternalization".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 146);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(), 146), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(), 146), unique_ptr_5e95::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesAfterExternalization_Test>>(TestFactoryImpl::<ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesAfterExternalization_Test>::internal_new_23406());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl ExternalStringTrackerTest_ExternalString_ExternalBackingStoreSizeIncreasesAfterExternalization_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringTrackerTest_ExternalString_PromotedThinString_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringTrackerTest_ExternalString_PromotedThinString_Test_vtable {
    pub destroy: unsafe fn(*mut ExternalStringTrackerTest_ExternalString_PromotedThinString_Test),
    pub delete: unsafe fn(*mut ExternalStringTrackerTest_ExternalString_PromotedThinString_Test),
    pub SetUp: unsafe fn(*mut ExternalStringTrackerTest_ExternalString_PromotedThinString_Test),
    pub TearDown: unsafe fn(*mut ExternalStringTrackerTest_ExternalString_PromotedThinString_Test),
    pub TestBody: unsafe fn(*mut ExternalStringTrackerTest_ExternalString_PromotedThinString_Test),
    pub Setup: unsafe fn(
        *mut ExternalStringTrackerTest_ExternalString_PromotedThinString_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ExternalStringTrackerTest_ExternalString_PromotedThinString_Test_VTABLE: rt::Const<(
    rt::VTable<ExternalStringTrackerTest_ExternalString_PromotedThinString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExternalStringTrackerTest_ExternalString_PromotedThinString_Test_vtable {
        destroy: ExternalStringTrackerTest_ExternalString_PromotedThinString_Test::dtor,
        delete: |p0| unsafe {
            ExternalStringTrackerTest_ExternalString_PromotedThinString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ExternalStringTrackerTest_ExternalString_PromotedThinString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ExternalStringTrackerTest_ExternalString_PromotedThinString_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const ExternalStringTrackerTest_ExternalString_PromotedThinString_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let isolate = WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        );
        let factory = crate::src::execution::isolate::Isolate::factory(WithIsolateScopeMixin::<
            WithIsolateMixin_WithCppHeap_TestWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        ));
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            // New external string in the old space.
            let string1 = Factory::NewExternalStringFromOneByte(
                factory,
                rt::new_at(
                    rt::operator_new(size_of::<TestOneByteResource>()) as *mut TestOneByteResource,
                    TestOneByteResource::new(StrDup(c"tests are great!".as_ptr()), std::ptr::null_mut::<i32>(), 0),
                ) as *mut String__ExternalOneByteStringResource,
            )
            .ToHandleChecked();
            // Internalize external string.
            let isymbol1 = Factory::InternalizeString_String_(factory, string1);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(IsInternalizedString_Tagged_HeapObject(
                        isymbol1.internal_op_deref_const_a21ff().base,
                    )),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_2, Message);
                        rt::temp!(t_5, basic_string<i8>);
                        rt::temp!(t_4, AssertHelper);
                        Message::ctor(t_2.p());
                        let a_3 = t_2.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_4.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            202,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_5.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsInternalizedString(*isymbol1)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_5.live()
                            }),
                        );
                        AssertHelper::op_assign(t_4.live(), a_3);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(IsExternalString_Tagged_HeapObject(
                        string1.internal_op_deref_const_a21ff().base,
                    )),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_6, Message);
                        rt::temp!(t_9, basic_string<i8>);
                        rt::temp!(t_8, AssertHelper);
                        Message::ctor(t_6.p());
                        let a_7 = t_6.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_8.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            203,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_9.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsExternalString(*string1)".as_ptr(),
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
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(HeapLayout::InYoungGeneration_Tagged_HeapObject(
                        isymbol1.internal_op_deref_const_a21ff().base,
                    )),
                    expected_result: false,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_10, Message);
                        rt::temp!(t_13, basic_string<i8>);
                        rt::temp!(t_12, AssertHelper);
                        Message::ctor(t_10.p());
                        let a_11 = t_10.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_12.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            204,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_13.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"HeapLayout::InYoungGeneration(*isymbol1)".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_13.live()
                            }),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
            // Collect thin string. References to the thin string will be updated to
            // point to the actual external string in the old space.
            TestWithHeapInternals::InvokeAtomicMinorGC(this as *mut TestWithHeapInternals);
        }
    }
}

pub static ExternalStringTrackerTest_ExternalString_PromotedThinString_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ExternalStringTrackerTest_ExternalString_PromotedThinString_Test_test_info_() {
    *ExternalStringTrackerTest_ExternalString_PromotedThinString_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bb39);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ExternalStringTrackerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"ExternalString_PromotedThinString".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 184);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(), 184), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(), 184), unique_ptr_bb39::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<ExternalStringTrackerTest_ExternalString_PromotedThinString_Test>>(TestFactoryImpl::<ExternalStringTrackerTest_ExternalString_PromotedThinString_Test>::internal_new_a3306());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl ExternalStringTrackerTest_ExternalString_PromotedThinString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}
