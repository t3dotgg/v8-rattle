// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/page-promotion-unittest.cc

use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::HandleScope;
use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_92fb3, reverse_iterator_e03f};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_8fd5};
use crate::lib::__vector::vector::vector_Handle_FixedArray;
use crate::lib::string::basic_string;
use crate::src::base::iterator::base_Reversed_T_104_62a3b;
use crate::src::base::logging::{CmpGEImpl_usize_i32, V8_Fatal};
use crate::src::copies::base::logging::CmpGTImpl_usize_u32;
use crate::src::flags::flags::{FlagValue, FlagValues, v8_flags};
use crate::src::handles::handles::Handle;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::Heap;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::new_spaces::{NewSpace, NewSpace_vtable};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::PagedSpaceBase;
use crate::src::objects::fixed_array::FixedArray;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_PagePromotionTest;
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, TestWithHeapInternals, WithCppHeap};
use crate::test_::unittests::test_utils::{
    WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin,
    WithIsolateMixin_WithCppHeap_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

// Tests don't work when --optimize-for-size is set.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagePromotionTest {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagePromotionTest_vtable {
    pub destroy: unsafe fn(*mut PagePromotionTest),
    pub delete: unsafe fn(*mut PagePromotionTest),
    pub SetUp: unsafe fn(*mut PagePromotionTest),
    pub TearDown: unsafe fn(*mut PagePromotionTest),
    pub TestBody: unsafe fn(*mut PagePromotionTest),
    pub Setup: unsafe fn(*mut PagePromotionTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PagePromotionTest_VTABLE: rt::Const<(rt::VTable<PagePromotionTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PagePromotionTest_vtable {
            destroy: PagePromotionTest::dtor,
            delete: |p0| unsafe {
                PagePromotionTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl PagePromotionTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) = &raw const PagePromotionTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

pub unsafe fn FindPageInNewSpace(handles: *const vector_Handle_FixedArray) -> *mut NormalPage {
    let range_1 = base_Reversed_T_104_62a3b::<Handle<FixedArray>>(handles);
    let mut begin_1 = range_1.base_begin_const_9c209();
    let end_1 = range_1.base_end_const_3780d();
    while __Cr_op_ne_T_T_222_92fb3::<Handle<FixedArray>>(begin_1, end_1) {
        let handle = *begin_1.__Cr_op_deref_const_74643();
        // One deref gets the Handle, the second deref gets the FixedArray.
        let candidate = NormalPage::FromHeapObject(handle.internal_op_deref_const_a21ff().base);
        if MemoryChunk::InNewSpace(BasePage::Chunk(candidate as *mut BasePage)) && {
            let this_1 = Heap::new_space(BasePage::heap(candidate as *const BasePage)) as *const NewSpace;
            ((**(this_1 as *const *const NewSpace_vtable)).IsPromotionCandidate)(
                this_1,
                candidate as *const MutablePage,
            )
        } {
            return candidate;
        }
        reverse_iterator_e03f::__Cr_op_inc_51e05(&raw mut begin_1);
    }
    std::ptr::null_mut::<NormalPage>()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagePromotionTest_PagePromotion_NewToOld_Test {
    pub base: PagePromotionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagePromotionTest_PagePromotion_NewToOld_Test_vtable {
    pub destroy: unsafe fn(*mut PagePromotionTest_PagePromotion_NewToOld_Test),
    pub delete: unsafe fn(*mut PagePromotionTest_PagePromotion_NewToOld_Test),
    pub SetUp: unsafe fn(*mut PagePromotionTest_PagePromotion_NewToOld_Test),
    pub TearDown: unsafe fn(*mut PagePromotionTest_PagePromotion_NewToOld_Test),
    pub TestBody: unsafe fn(*mut PagePromotionTest_PagePromotion_NewToOld_Test),
    pub Setup: unsafe fn(*mut PagePromotionTest_PagePromotion_NewToOld_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PagePromotionTest_PagePromotion_NewToOld_Test_VTABLE: rt::Const<(
    rt::VTable<PagePromotionTest_PagePromotion_NewToOld_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PagePromotionTest_PagePromotion_NewToOld_Test_vtable {
        destroy: PagePromotionTest_PagePromotion_NewToOld_Test::dtor,
        delete: |p0| unsafe {
            PagePromotionTest_PagePromotion_NewToOld_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PagePromotionTest_PagePromotion_NewToOld_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PagePromotionTest_PagePromotion_NewToOld_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PagePromotionTest::ctor(this as *mut PagePromotionTest);
        *(this as *mut *const rt::Table) =
            &raw const PagePromotionTest_PagePromotion_NewToOld_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        if !(*v8_flags.p()).page_promotion.to_bool() {
            return;
        }
        FlagValue::<i32>::Set_i32(&raw mut (*v8_flags.p()).page_promotion_threshold, 0);
        // Parallel evacuation messes with fragmentation in a way that objects that
        // should be copied in semi space are promoted to old space because of
        // fragmentation.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).parallel_compaction, false);
        // Parallel scavenge introduces too much fragmentation.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).parallel_scavenge, false);
        // We cannot optimize for size as we require a new space with more than one
        // page.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).optimize_for_size, false);
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<
                WithCppHeap<WithDefaultPlatformMixin<Test>>,
                0,
            >(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        {
            let _handle_scope = rt::scoped(HandleScope::new(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            >::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            ) as *mut Isolate));
            let heap =
                crate::src::execution::isolate::Isolate::heap(WithInternalIsolateMixin::<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                    >,
                ));
            // Ensure that the new space is empty so that the page to be promoted
            // does not contain the age mark.
            TestWithHeapInternals::EmptyNewSpaceUsingGC(this as *mut TestWithHeapInternals);
            let mut handles = vector_Handle_FixedArray::new();
            let _handles = rt::guard(&raw mut handles);
            TestWithHeapInternals::SimulateFullSpace_NewSpace_ptr(
                this as *mut TestWithHeapInternals,
                Heap::new_space(heap),
                &raw mut handles,
            );
            if (*v8_flags.p()).minor_ms.to_bool() {
                TestWithHeapInternals::InvokeMinorGC(this as *mut TestWithHeapInternals);
            }
            let _cmp = CmpGTImpl_usize_u32(vector_Handle_FixedArray::size(&raw const handles), 0);
            rt::check!(_cmp, V8_Fatal, c"handles.size() > 0u");
            let to_be_promoted_page = FindPageInNewSpace(&raw const handles);
            rt::check!(!to_be_promoted_page.is_null(), V8_Fatal, c"(to_be_promoted_page) != nullptr");
            let this_1 = Heap::new_space(heap) as *const NewSpace;
            rt::check!(
                ((**(this_1 as *const *const NewSpace_vtable)).IsPromotionCandidate)(
                    this_1,
                    to_be_promoted_page as *const MutablePage
                ),
                V8_Fatal,
                c"heap->new_space()->IsPromotionCandidate(to_be_promoted_page)"
            );
            // To perform a sanity check on live bytes we need to mark the heap.
            TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, true);
            // Sanity check that the page meets the requirements for promotion.
            let threshold_bytes = (((*v8_flags.p()).page_promotion_threshold.to_i32() as usize)
                .wrapping_mul(MemoryChunkLayout::AllocatableMemoryInDataPage())
                / 100) as i32;
            let _cmp = CmpGEImpl_usize_i32(
                MutablePage::live_bytes(to_be_promoted_page as *const MutablePage),
                threshold_bytes,
            );
            rt::check!(_cmp, V8_Fatal, c"to_be_promoted_page->live_bytes() >= threshold_bytes");
            // Actual checks: The page is in new space first, but is moved to old space
            // during a full GC.
            let this_2 = Heap::new_space(heap) as *const NewSpace;
            rt::check!(
                ((**(this_2 as *const *const NewSpace_vtable)).ContainsSlow)(
                    this_2,
                    BasePage::ChunkAddress(to_be_promoted_page as *const BasePage)
                ),
                V8_Fatal,
                c"heap->new_space()->ContainsSlow(to_be_promoted_page->ChunkAddress())"
            );
            rt::check!(
                !PagedSpaceBase::ContainsSlow(
                    Heap::old_space(heap) as *const PagedSpaceBase,
                    BasePage::ChunkAddress(to_be_promoted_page as *const BasePage)
                ),
                V8_Fatal,
                c"!heap->old_space()->ContainsSlow(to_be_promoted_page->ChunkAddress())"
            );
            TestWithHeapInternals::EmptyNewSpaceUsingGC(this as *mut TestWithHeapInternals);
            let this_3 = Heap::new_space(heap) as *const NewSpace;
            rt::check!(
                !((**(this_3 as *const *const NewSpace_vtable)).ContainsSlow)(
                    this_3,
                    BasePage::ChunkAddress(to_be_promoted_page as *const BasePage)
                ),
                V8_Fatal,
                c"!heap->new_space()->ContainsSlow(to_be_promoted_page->ChunkAddress())"
            );
            rt::check!(
                PagedSpaceBase::ContainsSlow(
                    Heap::old_space(heap) as *const PagedSpaceBase,
                    BasePage::ChunkAddress(to_be_promoted_page as *const BasePage)
                ),
                V8_Fatal,
                c"heap->old_space()->ContainsSlow(to_be_promoted_page->ChunkAddress())"
            );
        }
    }
}

pub static PagePromotionTest_PagePromotion_NewToOld_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PagePromotionTest_PagePromotion_NewToOld_Test_test_info_() {
    *PagePromotionTest_PagePromotion_NewToOld_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8fd5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PagePromotionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PagePromotion_NewToOld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/page-promotion-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    35,
                );
                t_2.live()
            },
            GetTypeId_PagePromotionTest(),
            SuiteApiResolver::<PagePromotionTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/page-promotion-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<PagePromotionTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/page-promotion-unittest.cc".as_ptr(),
                35,
            ),
            unique_ptr_8fd5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PagePromotionTest_PagePromotion_NewToOld_Test>>(
                    TestFactoryImpl::<PagePromotionTest_PagePromotion_NewToOld_Test>::internal_new_a47b1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PagePromotionTest_PagePromotion_NewToOld_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PagePromotionTest::dtor(this as *mut PagePromotionTest); }
}
