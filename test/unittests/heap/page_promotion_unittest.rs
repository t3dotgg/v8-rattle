// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/page-promotion-unittest.cc

use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::HandleScope;
use crate::lib::iterator::{__wrap_iter, ne_wrap_iter, reverse_iterator};
use crate::lib::memory::{UniquePtrPagePromotionTestPagePromotionNewToOldTest, allocator, make_unique};
use crate::lib::string::string;
use crate::lib::vector::VectorFixedArrayHandle;
use crate::src::base::iterator::reversed;
use crate::src::base::logging::{check, check_ge_4, check_not_null, v8_fatal};
use crate::src::copies::base::logging::cmp_gt_impl_lhs_usize;
use crate::src::execution::isolate;
use crate::src::flags::flags::{FlagValue, FlagValues, V8_FLAGS};
use crate::src::handles::handles::Handle;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::Heap;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::new_spaces::NewSpace;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::PagedSpaceBase;
use crate::src::objects::fixed_array::FixedArray;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_page_promotion_test;
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, TestWithHeapInternals};
use crate::test_::unittests::test_utils::{TestWithHeapInternalsAndContext, WithInternalIsolateMixinWithCppHeap};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

// Tests don't work when --optimize-for-size is set.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagePromotionTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl PagePromotionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(PAGE_PROMOTION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagePromotionTestVtable {
    pub destroy: unsafe fn(*mut PagePromotionTest),
    pub delete: unsafe fn(*mut PagePromotionTest),
    pub set_up: unsafe fn(*mut PagePromotionTest),
    pub tear_down: unsafe fn(*mut PagePromotionTest),
    pub test_body: unsafe fn(*mut PagePromotionTest),
    pub setup: unsafe fn(*mut PagePromotionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_PROMOTION_TEST_VTABLE: rt::Const<(rt::VTable<PagePromotionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PagePromotionTestVtable {
            destroy: PagePromotionTest::destroy,
            delete: |p0| unsafe {
                PagePromotionTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn find_page_in_new_space(handles: *const VectorFixedArrayHandle) -> *mut NormalPage {
    let range = reversed::<
        *const VectorFixedArrayHandle,
        reverse_iterator<__wrap_iter<*const Handle<FixedArray>>>,
        VectorFixedArrayHandle,
    >(handles);
    let mut begin = range.begin();
    let end = range.end();
    while ne_wrap_iter::<*const Handle<FixedArray>>(begin, end) {
        let handle = *begin.deref();
        // One deref gets the Handle, the second deref gets the FixedArray.
        let candidate = NormalPage::from_heap_object(handle.deref().base);
        if MemoryChunk::in_new_space(BasePage::chunk_mut(candidate as *mut BasePage))
            && NewSpace::is_promotion_candidate(
                Heap::new_space(BasePage::heap(candidate as *const BasePage)),
                candidate as *const MutablePage,
            )
        {
            return candidate;
        }
        reverse_iterator::<__wrap_iter<*const Handle<FixedArray>>>::inc_2(&raw mut begin);
    }
    std::ptr::null_mut::<NormalPage>()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagePromotionTestPagePromotionNewToOldTest {
    pub base: PagePromotionTest,
}

impl PagePromotionTestPagePromotionNewToOldTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        if !V8_FLAGS.incremental_marking.to_bool() {
            return;
        }
        if !V8_FLAGS.page_promotion.to_bool() {
            return;
        }
        FlagValue::<i32>::set(&raw mut (*V8_FLAGS.p()).page_promotion_threshold, 0);
        // Parallel evacuation messes with fragmentation in a way that objects that
        // should be copied in semi space are promoted to old space because of
        // fragmentation.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).parallel_compaction, false);
        // Parallel scavenge introduces too much fragmentation.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).parallel_scavenge, false);
        // We cannot optimize for size as we require a new space with more than one
        // page.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).optimize_for_size, false);
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(
                    this as *const WithInternalIsolateMixinWithCppHeap
                )
            )
        );
        {
            let _handle_scope = rt::scoped(HandleScope::new(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(
                    this as *const WithInternalIsolateMixinWithCppHeap,
                ) as *mut Isolate,
            ));
            let heap = isolate::Isolate::heap_mut(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(
                    this as *const WithInternalIsolateMixinWithCppHeap,
                ),
            );
            // Ensure that the new space is empty so that the page to be promoted
            // does not contain the age mark.
            TestWithHeapInternals::empty_new_space_using_gc(this as *mut TestWithHeapInternals);
            rt::scoped!(VectorFixedArrayHandle, handles = VectorFixedArrayHandle::new());
            TestWithHeapInternals::simulate_full_space_new_space(
                this as *mut TestWithHeapInternals,
                Heap::new_space(heap),
                &raw mut handles,
            );
            if V8_FLAGS.minor_ms.to_bool() {
                TestWithHeapInternals::invoke_minor_gc(this as *mut TestWithHeapInternals);
            }
            let _cmp = cmp_gt_impl_lhs_usize(VectorFixedArrayHandle::size(&raw const handles), 0);
            rt::check!(_cmp, v8_fatal, c"handles.size() > 0u");
            let to_be_promoted_page = find_page_in_new_space(&raw const handles);
            check_not_null!(to_be_promoted_page, c"(to_be_promoted_page) != nullptr");
            check!(
                NewSpace::is_promotion_candidate(Heap::new_space(heap), to_be_promoted_page as *const MutablePage),
                c"heap->new_space()->IsPromotionCandidate(to_be_promoted_page)"
            );
            // To perform a sanity check on live bytes we need to mark the heap.
            TestWithHeapInternals::simulate_incremental_marking(this as *mut TestWithHeapInternals, true);
            // Sanity check that the page meets the requirements for promotion.
            let threshold_bytes = ((V8_FLAGS.page_promotion_threshold.to_i32() as usize)
                .wrapping_mul(MemoryChunkLayout::allocatable_memory_in_data_page())
                / 100) as i32;
            check_ge_4!(
                MutablePage::live_bytes(to_be_promoted_page as *const MutablePage),
                threshold_bytes,
                c"to_be_promoted_page->live_bytes() >= threshold_bytes"
            );
            // Actual checks: The page is in new space first, but is moved to old space
            // during a full GC.
            check!(
                NewSpace::contains_slow(
                    Heap::new_space(heap),
                    BasePage::chunk_address(to_be_promoted_page as *const BasePage)
                ),
                c"heap->new_space()->ContainsSlow(to_be_promoted_page->ChunkAddress())"
            );
            check!(
                !PagedSpaceBase::contains_slow(
                    Heap::old_space(heap) as *const PagedSpaceBase,
                    BasePage::chunk_address(to_be_promoted_page as *const BasePage)
                ),
                c"!heap->old_space()->ContainsSlow(to_be_promoted_page->ChunkAddress())"
            );
            TestWithHeapInternals::empty_new_space_using_gc(this as *mut TestWithHeapInternals);
            check!(
                !NewSpace::contains_slow(
                    Heap::new_space(heap),
                    BasePage::chunk_address(to_be_promoted_page as *const BasePage)
                ),
                c"!heap->new_space()->ContainsSlow(to_be_promoted_page->ChunkAddress())"
            );
            check!(
                PagedSpaceBase::contains_slow(
                    Heap::old_space(heap) as *const PagedSpaceBase,
                    BasePage::chunk_address(to_be_promoted_page as *const BasePage)
                ),
                c"heap->old_space()->ContainsSlow(to_be_promoted_page->ChunkAddress())"
            );
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"PagePromotionTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"PagePromotion_NewToOld".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/page-promotion-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 35)).0, get_type_id_page_promotion_test(), SuiteApiResolver::<PagePromotionTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/page-promotion-unittest.cc".as_ptr(), 35), SuiteApiResolver::<PagePromotionTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/page-promotion-unittest.cc".as_ptr(), 35), UniquePtrPagePromotionTestPagePromotionNewToOldTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<PagePromotionTestPagePromotionNewToOldTest>, UniquePtrPagePromotionTestPagePromotionNewToOldTest>(TestFactoryImpl::<PagePromotionTestPagePromotionNewToOldTest>::new_page_promotion_test_page_promotion_new_to_old_test())).0) as *mut TestFactoryBase)
    };
}

impl PagePromotionTestPagePromotionNewToOldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PagePromotionTest::construct(this as *mut PagePromotionTest);
        *(this as *mut *const rt::Table) = rt::table!(PAGE_PROMOTION_TEST_PAGE_PROMOTION_NEW_TO_OLD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PagePromotionTest::destroy(this as *mut PagePromotionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagePromotionTestPagePromotionNewToOldTestVtable {
    pub destroy: unsafe fn(*mut PagePromotionTestPagePromotionNewToOldTest),
    pub delete: unsafe fn(*mut PagePromotionTestPagePromotionNewToOldTest),
    pub set_up: unsafe fn(*mut PagePromotionTestPagePromotionNewToOldTest),
    pub tear_down: unsafe fn(*mut PagePromotionTestPagePromotionNewToOldTest),
    pub test_body: unsafe fn(*mut PagePromotionTestPagePromotionNewToOldTest),
    pub setup: unsafe fn(*mut PagePromotionTestPagePromotionNewToOldTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_PROMOTION_TEST_PAGE_PROMOTION_NEW_TO_OLD_TEST_VTABLE: rt::Const<(
    rt::VTable<PagePromotionTestPagePromotionNewToOldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PagePromotionTestPagePromotionNewToOldTestVtable {
        destroy: PagePromotionTestPagePromotionNewToOldTest::destroy,
        delete: |p0| unsafe {
            PagePromotionTestPagePromotionNewToOldTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PagePromotionTestPagePromotionNewToOldTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
