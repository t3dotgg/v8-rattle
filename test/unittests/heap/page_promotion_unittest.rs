// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/page-promotion-unittest.cc

use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::HandleScope;
use crate::lib::iterator::{ReverseIteratorFixedArray, ne_ptr___wrap_iter};
use crate::lib::memory::{UniquePtrPagePromotionTestPagePromotionNewToOldTest, allocator, make_unique};
use crate::lib::string::basic_string;
use crate::lib::vector::VectorFixedArrayHandleAllocator;
use crate::src::base::iterator::reversed;
use crate::src::base::logging::{check, check_not_null, cmp_ge_impl_i32_usize, v8_fatal};
use crate::src::copies::base::logging::cmp_gt_impl_lhs_usize;
use crate::src::execution::isolate;
use crate::src::flags::flags::{FlagValue, FlagValues, V8_FLAGS};
use crate::src::handles::handles::Handle;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::Heap;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::new_spaces::{NewSpace, NewSpaceVtable};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::PagedSpaceBase;
use crate::src::objects::fixed_array::FixedArray;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_page_promotion_test;
use crate::test_::unittests::heap::heap_utils::{
    ManualGCScope,
    WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
};
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithCppHeap,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

// Tests don't work when --optimize-for-size is set.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagePromotionTest {
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl PagePromotionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) = &raw const PAGE_PROMOTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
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

pub unsafe fn find_page_in_new_space(handles: *const VectorFixedArrayHandleAllocator) -> *mut NormalPage {
    let range =
        reversed::<*const VectorFixedArrayHandleAllocator, ReverseIteratorFixedArray, VectorFixedArrayHandleAllocator>(
            handles,
        );
    let mut begin = range.begin();
    let end = range.end();
    while ne_ptr___wrap_iter::<*const Handle<FixedArray>>(begin, end) {
        let handle = *begin.deref_4();
        // One deref gets the Handle, the second deref gets the FixedArray.
        let candidate = NormalPage::from_heap_object(handle.deref().base);
        if MemoryChunk::in_new_space(BasePage::chunk(candidate as *mut BasePage)) && {
            let object = Heap::new_space(BasePage::heap(candidate as *const BasePage)) as *const NewSpace;
            ((**(object as *const *const NewSpaceVtable)).is_promotion_candidate)(
                object,
                candidate as *const MutablePage,
            )
        } {
            return candidate;
        }
        ReverseIteratorFixedArray::inc(&raw mut begin);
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
        if !(*V8_FLAGS.p()).incremental_marking.to_bool() {
            return;
        }
        if !(*V8_FLAGS.p()).page_promotion.to_bool() {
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
        rt::object!(manual_gc_scope = ManualGCScope::construct(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>)));
        {
            let _handle_scope = rt::scoped(
                HandleScope::new(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                >::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                    >,
                ) as *mut Isolate),
            );
            let heap = isolate::Isolate::heap(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>));
            // Ensure that the new space is empty so that the page to be promoted
            // does not contain the age mark.
            WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::empty_new_space_using_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
            rt::scoped!(VectorFixedArrayHandleAllocator, handles = VectorFixedArrayHandleAllocator::new());
            WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::simulate_full_space_new_space(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin, Heap::new_space(heap), &raw mut handles);
            if (*V8_FLAGS.p()).minor_ms.to_bool() {
                WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_minor_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
            }
            let _cmp = cmp_gt_impl_lhs_usize(VectorFixedArrayHandleAllocator::size(&raw const handles), 0);
            rt::check!(_cmp, v8_fatal, c"handles.size() > 0u");
            let to_be_promoted_page = find_page_in_new_space(&raw const handles);
            check_not_null!(to_be_promoted_page, c"(to_be_promoted_page) != nullptr");
            let object = Heap::new_space(heap) as *const NewSpace;
            rt::check!(
                ((**(object as *const *const NewSpaceVtable)).is_promotion_candidate)(
                    object,
                    to_be_promoted_page as *const MutablePage
                ),
                v8_fatal,
                c"heap->new_space()->IsPromotionCandidate(to_be_promoted_page)"
            );
            // To perform a sanity check on live bytes we need to mark the heap.
            WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::simulate_incremental_marking(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin, true);
            // Sanity check that the page meets the requirements for promotion.
            let threshold_bytes = (((*V8_FLAGS.p()).page_promotion_threshold.to_i32() as usize)
                .wrapping_mul(MemoryChunkLayout::allocatable_memory_in_data_page())
                / 100) as i32;
            let _cmp = cmp_ge_impl_i32_usize(
                MutablePage::live_bytes(to_be_promoted_page as *const MutablePage),
                threshold_bytes,
            );
            rt::check!(_cmp, v8_fatal, c"to_be_promoted_page->live_bytes() >= threshold_bytes");
            // Actual checks: The page is in new space first, but is moved to old space
            // during a full GC.
            let object_2 = Heap::new_space(heap) as *const NewSpace;
            rt::check!(
                ((**(object_2 as *const *const NewSpaceVtable)).contains_slow)(
                    object_2,
                    BasePage::chunk_address(to_be_promoted_page as *const BasePage)
                ),
                v8_fatal,
                c"heap->new_space()->ContainsSlow(to_be_promoted_page->ChunkAddress())"
            );
            check!(
                !PagedSpaceBase::contains_slow(
                    Heap::old_space(heap) as *const PagedSpaceBase,
                    BasePage::chunk_address(to_be_promoted_page as *const BasePage)
                ),
                c"!heap->old_space()->ContainsSlow(to_be_promoted_page->ChunkAddress())"
            );
            WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::empty_new_space_using_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
            let object_3 = Heap::new_space(heap) as *const NewSpace;
            rt::check!(
                !((**(object_3 as *const *const NewSpaceVtable)).contains_slow)(
                    object_3,
                    BasePage::chunk_address(to_be_promoted_page as *const BasePage)
                ),
                v8_fatal,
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPagePromotionTestPagePromotionNewToOldTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PagePromotionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PagePromotion_NewToOld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_page_promotion_test(),
            SuiteApiResolver::<PagePromotionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/page-promotion-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<PagePromotionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/page-promotion-unittest.cc".as_ptr(),
                35,
            ),
            UniquePtrPagePromotionTestPagePromotionNewToOldTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PagePromotionTestPagePromotionNewToOldTest>>(TestFactoryImplVtable::<PagePromotionTestPagePromotionNewToOldTest>::new_page_promotion_test_page_promotion_new_to_old_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PagePromotionTestPagePromotionNewToOldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PagePromotionTest::construct(this as *mut PagePromotionTest);
        *(this as *mut *const rt::Table) =
            &raw const PAGE_PROMOTION_TEST_PAGE_PROMOTION_NEW_TO_OLD_TEST_VTABLE.0.0.slots as *const rt::Table;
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
