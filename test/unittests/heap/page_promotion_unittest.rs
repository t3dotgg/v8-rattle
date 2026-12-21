// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/page-promotion-unittest.cc

use std::ptr;
use crate::include::v8_local_handle::HandleScope;
use crate::lib::iterator::ne_ptr___wrap_iter;
use crate::lib::memory::{UniquePtrPagePromotionTestPagePromotionNewToOldTest, allocator, make_unique};
use crate::lib::string::string;
use crate::lib::vector::VectorFixedArrayHandle;
use crate::src::base::iterator::reversed_vector;
use crate::src::base::logging::{check, check_ge_2, check_gt, check_not_null};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::normal_page::NormalPage;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_page_promotion_test;
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, TestWithHeapInternals};
use crate::test_::unittests::test_utils::{TestWithHeapInternalsAndContext, WithInternalIsolateMixinWithCppHeap};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

// Tests don't work when --optimize-for-size is set.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagePromotionTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(PagePromotionTest, base: TestWithHeapInternalsAndContext);

impl PagePromotionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PAGE_PROMOTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
        type_info: ptr::null(),
        slots: PagePromotionTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

pub unsafe fn find_page_in_new_space(handles: Ptr<VectorFixedArrayHandle>) -> Ptr<NormalPage> {
    let range = reversed_vector(handles);
    let begin = range.begin_2();
    let end = range.end_2();
    while ne_ptr___wrap_iter(begin, end) {
        let handle = *begin.deref();
        // One deref gets the Handle, the second deref gets the FixedArray.
        let candidate = NormalPage::from_heap_object(handle.deref().base);
        if candidate.chunk_mut().in_new_space() && candidate.heap().new_space().is_promotion_candidate(candidate.cast())
        {
            return candidate;
        }
        begin.inc();
    }
    Ptr::null()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagePromotionTestPagePromotionNewToOldTest {
    pub base: PagePromotionTest,
}

rt::derives!(PagePromotionTestPagePromotionNewToOldTest, base: PagePromotionTest);

impl PagePromotionTestPagePromotionNewToOldTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        if !V8_FLAGS.incremental_marking.to_value() {
            return;
        }
        if !V8_FLAGS.page_promotion.to_value() {
            return;
        }
        V8_FLAGS.page_promotion_threshold.set(0);
        // Parallel evacuation messes with fragmentation in a way that objects that
        // should be copied in semi space are promoted to old space because of
        // fragmentation.
        V8_FLAGS.parallel_compaction.set(false);
        // Parallel scavenge introduces too much fragmentation.
        V8_FLAGS.parallel_scavenge.set(false);
        // We cannot optimize for size as we require a new space with more than one
        // page.
        V8_FLAGS.optimize_for_size.set(false);
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self)
            )
        );
        let _handle_scope = rt::scoped(HandleScope::new(
            WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self).cast(),
        ));
        let heap = WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self).heap_mut();
        // Ensure that the new space is empty so that the page to be promoted
        // does not contain the age mark.
        TestWithHeapInternals::empty_new_space_using_gc(self);
        rt::scoped!(VectorFixedArrayHandle, handles = VectorFixedArrayHandle::new());
        TestWithHeapInternals::simulate_full_space_new_space(self, heap.new_space(), handles.p());
        if V8_FLAGS.minor_ms.to_value() {
            TestWithHeapInternals::invoke_minor_gc(self);
        }
        check_gt!(handles.size(), 0, c"handles.size() > 0u");
        let to_be_promoted_page = find_page_in_new_space(handles.p());
        check_not_null!(to_be_promoted_page, c"(to_be_promoted_page) != nullptr");
        check!(
            heap.new_space().is_promotion_candidate(to_be_promoted_page.cast()),
            c"heap->new_space()->IsPromotionCandidate(to_be_promoted_page)"
        );
        // To perform a sanity check on live bytes we need to mark the heap.
        TestWithHeapInternals::simulate_incremental_marking(self, true);
        // Sanity check that the page meets the requirements for promotion.
        let threshold_bytes = ((V8_FLAGS.page_promotion_threshold.to_value() as usize)
            .wrapping_mul(MemoryChunkLayout::allocatable_memory_in_data_page())
            / 100) as i32;
        check_ge_2!(
            to_be_promoted_page.live_bytes(),
            threshold_bytes,
            c"to_be_promoted_page->live_bytes() >= threshold_bytes"
        );
        // Actual checks: The page is in new space first, but is moved to old space
        // during a full GC.
        check!(
            heap.new_space().contains_slow(to_be_promoted_page.chunk_address()),
            c"heap->new_space()->ContainsSlow(to_be_promoted_page->ChunkAddress())"
        );
        check!(
            !heap.old_space().contains_slow(to_be_promoted_page.chunk_address()),
            c"!heap->old_space()->ContainsSlow(to_be_promoted_page->ChunkAddress())"
        );
        TestWithHeapInternals::empty_new_space_using_gc(self);
        check!(
            !heap.new_space().contains_slow(to_be_promoted_page.chunk_address()),
            c"!heap->new_space()->ContainsSlow(to_be_promoted_page->ChunkAddress())"
        );
        check!(
            heap.old_space().contains_slow(to_be_promoted_page.chunk_address()),
            c"heap->old_space()->ContainsSlow(to_be_promoted_page->ChunkAddress())"
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PagePromotionTest".p(), rt::zeroed!(allocator<i8>))).0), c"PagePromotion_NewToOld".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/page-promotion-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 35)).0), get_type_id_page_promotion_test(), SuiteApiResolver::<PagePromotionTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/page-promotion-unittest.cc".p(), 35), SuiteApiResolver::<PagePromotionTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/page-promotion-unittest.cc".p(), 35), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPagePromotionTestPagePromotionNewToOldTest>(TestFactoryImpl::<PagePromotionTestPagePromotionNewToOldTest>::new_page_promotion_test_page_promotion_new_to_old_test())).0).release().cast())
    };
}

impl PagePromotionTestPagePromotionNewToOldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PagePromotionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PAGE_PROMOTION_TEST_PAGE_PROMOTION_NEW_TO_OLD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PagePromotionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: PagePromotionTestPagePromotionNewToOldTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
